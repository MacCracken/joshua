//! [`PhysicsBridge`] on top of the impetus physics engine.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use hisab::{DQuat, DVec3};
use tracing::{debug, trace};

use super::contact::{self, Pose};
use super::{
    BodyType, ColliderShape, PhysicsBridge, PhysicsConfig, PhysicsEvent, PhysicsMaterial,
    RigidBodyDesc,
};
use crate::error::{JoshuaError, Result};
use crate::world::{EntityId, World};

/// More steps than this in one call are refused: it would take minutes, and is a mistake.
const MAX_STEPS_PER_CALL: f64 = 10_000.0;

/// What a ray hit, see [`ImpetusBridge::raycast`].
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PhysicsRayHit {
    /// The entity whose collider was hit.
    pub entity_id: EntityId,
    /// Where it was hit, in world space.
    pub point: [f64; 3],
    /// Surface normal at that point.
    pub normal: [f64; 3],
    /// Distance from the origin of the ray.
    pub distance: f64,
}

/// A body in the physics world.
#[derive(Debug, Clone)]
struct Body {
    handle: impetus::BodyHandle,
    collider: impetus::ColliderHandle,
    shape: ColliderShape,
    material: PhysicsMaterial,
    /// The shape as impetus has it: turned by `base`.
    turned_shape: impetus::ColliderShape,
    /// The part of the entity's rotation that is built into the shape. Impetus adds a turn
    /// about the Z axis to it, which is all it can report.
    base: DQuat,
    /// The entity's rotation that `base` and the turn stand for.
    rotation: [f64; 3],
}

/// Rigid body physics for joshua entities, simulated by impetus.
///
/// Give each entity a body with [`add_body`](PhysicsBridge::add_body), then call
/// [`Simulation::step_physics`](crate::simulation::Simulation::step_physics) in every tick.
/// The same calls give the same results, bit for bit, on the same platform.
///
/// Impetus sets some limits:
///
/// - It reports rotation about the Z axis (roll) only. An entity keeps the pitch and yaw that
///   you give it, and collides accordingly. But a body that tips over about X or Y does so
///   unseen: set [`RigidBodyDesc::rotation_locked`] for characters.
/// - It does not collide triangle meshes. Bodies with [`ColliderShape::TriMesh`] are refused.
pub struct ImpetusBridge {
    physics: impetus::PhysicsWorld,
    bodies: BTreeMap<EntityId, Body>,
    entities: HashMap<impetus::ColliderHandle, EntityId>,
    /// Pairs in contact, the smaller ID first.
    touching: BTreeSet<(EntityId, EntityId)>,
    /// Contacts that ended because a body was removed, for the next step.
    ended: Vec<PhysicsEvent>,
    /// Time that was asked for but not simulated yet: less than one step.
    remainder: f64,
}

impl std::fmt::Debug for ImpetusBridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImpetusBridge")
            .field("bodies", &self.bodies)
            .field("touching", &self.touching)
            .field("remainder", &self.remainder)
            .finish_non_exhaustive()
    }
}

impl ImpetusBridge {
    /// Create an empty physics world.
    ///
    /// `timestep` is the length of a physics step in seconds. Use the
    /// [`dt`](crate::simulation::SimulationConfig::dt) of the simulation to get one per tick.
    ///
    /// Returns an error if the configuration or the timestep is not usable.
    pub fn new(config: &PhysicsConfig, timestep: f64) -> Result<Self> {
        let physics = impetus::PhysicsWorld::try_new(impetus::WorldConfig {
            timestep,
            gravity: config.gravity,
            velocity_iterations: config.solver_iterations,
            sub_steps: config.substeps,
            ..impetus::WorldConfig::default()
        })
        .map_err(|e| JoshuaError::InvalidParameter(format!("physics: {e}")))?;
        Ok(Self {
            physics,
            bodies: BTreeMap::new(),
            entities: HashMap::new(),
            touching: BTreeSet::new(),
            ended: Vec::new(),
            remainder: 0.0,
        })
    }

    /// Number of bodies.
    #[must_use]
    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }

    /// Whether an entity has a body.
    #[must_use]
    pub fn has_body(&self, entity_id: EntityId) -> bool {
        self.bodies.contains_key(&entity_id)
    }

    /// Whether two entities are in contact, as of the last step.
    #[must_use]
    pub fn are_touching(&self, a: EntityId, b: EntityId) -> bool {
        self.touching.contains(&ordered(a, b))
    }

    /// The velocity of an entity's body, in units per second.
    #[must_use]
    pub fn velocity(&self, entity_id: EntityId) -> Option<[f64; 3]> {
        let body = self.bodies.get(&entity_id)?;
        let state = self.physics.get_body_state(body.handle).ok()?;
        Some(state.linear_velocity)
    }

    /// Set the velocity of an entity's body. A kinematic body moves with it for good.
    ///
    /// Returns an error if the entity has no body or the velocity is not finite.
    pub fn set_velocity(&mut self, entity_id: EntityId, velocity: [f64; 3]) -> Result<()> {
        check_finite("velocity", &velocity)?;
        let handle = self.body(entity_id)?.handle;
        let mut state = self.physics.get_body_state(handle).map_err(error)?;
        state.linear_velocity = velocity;
        self.physics.set_body_state(handle, &state).map_err(error)
    }

    /// The first body that a ray hits.
    ///
    /// Sees spheres, boxes and capsules. Convex hulls are invisible to it, and so are tilted
    /// boxes and capsules, which are simulated as hulls.
    #[must_use]
    pub fn raycast(
        &self,
        origin: [f64; 3],
        direction: [f64; 3],
        max_distance: f64,
    ) -> Option<PhysicsRayHit> {
        let hit = self.physics.raycast(origin, direction, max_distance)?;
        Some(PhysicsRayHit {
            entity_id: *self.entities.get(&hit.collider)?,
            point: hit.point,
            normal: hit.normal,
            distance: hit.distance,
        })
    }

    fn body(&self, entity_id: EntityId) -> Result<&Body> {
        self.bodies.get(&entity_id).ok_or_else(|| {
            JoshuaError::SimulationError(format!("entity {entity_id} has no physics body"))
        })
    }

    fn pose(&self, body: &Body) -> Option<Pose<'_>> {
        let state = self.physics.get_body_state(body.handle).ok()?;
        let shape = &self
            .bodies
            .get(self.entities.get(&body.collider)?)?
            .turned_shape;
        Some(Pose {
            shape,
            position: DVec3::from_array(state.position),
            rotation: DQuat::from_rotation_z(state.rotation),
        })
    }

    fn started(&mut self, a: EntityId, b: EntityId) -> Option<PhysicsEvent> {
        let contact = contact::find(
            &self.pose(self.bodies.get(&a)?)?,
            &self.pose(self.bodies.get(&b)?)?,
        );
        self.touching
            .insert(ordered(a, b))
            .then(|| PhysicsEvent::CollisionStarted {
                entity_a: a,
                entity_b: b,
                contact_point: contact.point.to_array(),
                normal: contact.normal.to_array(),
            })
    }

    fn stopped(&mut self, a: EntityId, b: EntityId) -> Option<PhysicsEvent> {
        self.touching
            .remove(&ordered(a, b))
            .then_some(PhysicsEvent::CollisionEnded {
                entity_a: a,
                entity_b: b,
            })
    }

    /// Give the body the position and rotation of its entity.
    fn place(&mut self, entity_id: EntityId, position: [f64; 3], rotation: [f64; 3]) -> Result<()> {
        check_finite("position", &position)?;
        check_finite("rotation", &rotation)?;
        let body = self.body(entity_id)?;
        let mut state = self.physics.get_body_state(body.handle).map_err(error)?;
        state.position = position;

        if rotation != body.rotation {
            let (base, turn) = split_rotation(rotation);
            let (handle, collider) = (body.handle, body.collider);
            state.rotation = turn;
            if base != body.base {
                let desc = collider_desc(&body.shape, &body.material, base)?;
                let turned_shape = desc.shape.clone();
                self.physics.remove_collider(collider).map_err(error)?;
                let new_collider = self.physics.add_collider(handle, desc);
                self.entities.remove(&collider);
                self.entities.insert(new_collider, entity_id);
                if let Some(body) = self.bodies.get_mut(&entity_id) {
                    body.collider = new_collider;
                    body.turned_shape = turned_shape;
                    body.base = base;
                }
                // Impetus starts these contacts afresh.
                self.end_contacts(entity_id);
            }
            if let Some(body) = self.bodies.get_mut(&entity_id) {
                body.rotation = rotation;
            }
        }
        let handle = self.body(entity_id)?.handle;
        self.physics.set_body_state(handle, &state).map_err(error)
    }

    /// Report the contacts of an entity as ended, and wake what it has touched.
    fn end_contacts(&mut self, entity_id: EntityId) {
        let pairs: Vec<_> = self
            .touching
            .iter()
            .filter(|(a, b)| *a == entity_id || *b == entity_id)
            .copied()
            .collect();
        for (a, b) in pairs {
            self.touching.remove(&(a, b));
            self.ended.push(PhysicsEvent::CollisionEnded {
                entity_a: a,
                entity_b: b,
            });
            let other = if a == entity_id { b } else { a };
            if let Some(body) = self.bodies.get(&other) {
                // Something that sleeps on a removed body would hang in the air.
                self.physics
                    .apply_force(body.handle, impetus::Force::new(0.0, 0.0, 0.0));
            }
        }
    }
}

impl PhysicsBridge for ImpetusBridge {
    /// Add a rigid body for a joshua entity. Replaces the one it had.
    ///
    /// Returns an error if a value is not finite, a size, density or friction is negative or
    /// zero where it must not be, or the shape is a triangle mesh.
    fn add_body(&mut self, desc: &RigidBodyDesc) -> Result<()> {
        check_finite("position", &desc.position)?;
        check_finite("rotation", &desc.rotation)?;
        check_finite("velocity", &desc.linear_velocity)?;
        check_finite("angular velocity", &desc.angular_velocity)?;
        let [spin_x, spin_y, spin_z] = desc.angular_velocity;
        if spin_x != 0.0 || spin_y != 0.0 {
            return Err(JoshuaError::InvalidParameter(
                "impetus can only spin bodies about the Z axis".into(),
            ));
        }
        let (base, turn) = split_rotation(desc.rotation);
        let collider = collider_desc(&desc.shape, &desc.material, base)?;
        let turned_shape = collider.shape.clone();

        self.remove_body(desc.entity_id)?;
        let handle = self.physics.add_body(impetus::BodyDesc {
            body_type: match desc.body_type {
                BodyType::Dynamic => impetus::BodyType::Dynamic,
                BodyType::Kinematic => impetus::BodyType::Kinematic,
                BodyType::Static => impetus::BodyType::Static,
            },
            position: desc.position,
            rotation: turn,
            linear_velocity: desc.linear_velocity,
            angular_velocity: spin_z,
            fixed_rotation: desc.rotation_locked,
            gravity_scale: (!desc.gravity_enabled).then_some(0.0),
            ..impetus::BodyDesc::default()
        });
        let collider = self.physics.add_collider(handle, collider);
        self.entities.insert(collider, desc.entity_id);
        self.bodies.insert(
            desc.entity_id,
            Body {
                handle,
                collider,
                shape: desc.shape.clone(),
                material: desc.material.clone(),
                turned_shape,
                base,
                rotation: desc.rotation,
            },
        );
        debug!(entity_id = %desc.entity_id, body_type = ?desc.body_type, "physics body added");
        Ok(())
    }

    /// Remove a body. Does nothing if the entity has none.
    ///
    /// Its contacts are reported as ended by the next step.
    fn remove_body(&mut self, entity_id: EntityId) -> Result<()> {
        let Some(body) = self.bodies.remove(&entity_id) else {
            return Ok(());
        };
        self.end_contacts(entity_id);
        self.entities.remove(&body.collider);
        self.physics.remove_body(body.handle).map_err(error)?;
        debug!(%entity_id, "physics body removed");
        Ok(())
    }

    /// Apply a force in newtons to the center of a body. It lasts for the next physics step.
    fn apply_force(&mut self, entity_id: EntityId, force: [f64; 3]) -> Result<()> {
        check_finite("force", &force)?;
        let handle = self.body(entity_id)?.handle;
        let [x, y, z] = force;
        self.physics
            .apply_force(handle, impetus::Force::new(x, y, z));
        Ok(())
    }

    /// Apply an impulse in newton-seconds to the center of a body.
    fn apply_impulse(&mut self, entity_id: EntityId, impulse: [f64; 3]) -> Result<()> {
        check_finite("impulse", &impulse)?;
        let handle = self.body(entity_id)?.handle;
        let [x, y, z] = impulse;
        self.physics
            .apply_impulse(handle, impetus::Impulse::new(x, y, z));
        Ok(())
    }

    /// Simulate `dt` seconds, in as many steps as fit. What is left counts for the next call.
    fn step(&mut self, dt: f64) -> Result<Vec<PhysicsEvent>> {
        let timestep = self.physics.timestep();
        if !(0.0..=MAX_STEPS_PER_CALL * timestep).contains(&dt) {
            return Err(JoshuaError::InvalidParameter(format!(
                "cannot simulate {dt} s of physics in steps of {timestep} s"
            )));
        }
        // Without the tolerance, a rounding error would skip a step now and then.
        let steps = ((self.remainder + dt) / timestep + 1e-6).floor();
        self.remainder = (self.remainder + dt - steps * timestep).max(0.0);

        let mut events = std::mem::take(&mut self.ended);
        for _ in 0..steps as u64 {
            self.physics.step();
            for event in self.physics.collision_events().to_vec() {
                use impetus::CollisionEvent::{Started, Stopped};
                let (a, b, started) = match event {
                    Started {
                        collider_a,
                        collider_b,
                    } => (collider_a, collider_b, true),
                    Stopped {
                        collider_a,
                        collider_b,
                    } => (collider_a, collider_b, false),
                    _ => continue,
                };
                let (Some(&a), Some(&b)) = (self.entities.get(&a), self.entities.get(&b)) else {
                    continue;
                };
                events.extend(if started {
                    self.started(a, b)
                } else {
                    self.stopped(a, b)
                });
            }
        }
        trace!(steps, events = events.len(), "physics stepped");
        Ok(events)
    }

    /// Take over what the game did to the world: move bodies whose entity was moved or turned,
    /// and remove those whose entity is gone.
    ///
    /// Call [`sync_to_world`](PhysicsBridge::sync_to_world) after each step. Otherwise this
    /// takes the movement of the bodies for a change by the game, and moves them back.
    fn sync_from_world(&mut self, world: &World) -> Result<()> {
        let ids: Vec<EntityId> = self.bodies.keys().copied().collect();
        for id in ids {
            let Some(entity) = world.get(id) else {
                self.remove_body(id)?;
                continue;
            };
            let body = self.body(id)?;
            let state = self.physics.get_body_state(body.handle).map_err(error)?;
            if entity.position != state.position || entity.rotation != body.rotation_at(&state) {
                self.place(id, entity.position, entity.rotation)?;
            }
        }
        Ok(())
    }

    fn sync_to_world(&self, world: &mut World) -> Result<()> {
        for (id, body) in &self.bodies {
            let state = self.physics.get_body_state(body.handle).map_err(error)?;
            let rotation = body.rotation_at(&state);
            let moved = world
                .get(*id)
                .is_some_and(|e| e.position != state.position || e.rotation != rotation);
            // Borrowing an entity mutably drops the spatial index of the world.
            if moved && let Some(entity) = world.get_mut(*id) {
                entity.position = state.position;
                entity.rotation = rotation;
            }
        }
        Ok(())
    }
}

impl Body {
    /// The rotation of the entity when impetus has the body in this state.
    fn rotation_at(&self, state: &impetus::BodyState) -> [f64; 3] {
        let (_, turn) = split_rotation(self.rotation);
        // Do not send an angle that did not change through a conversion that rounds it.
        if turn == state.rotation || angle_difference(turn, state.rotation).abs() < 1e-12 {
            self.rotation
        } else if self.base == DQuat::IDENTITY {
            [0.0, 0.0, state.rotation]
        } else {
            euler(DQuat::from_rotation_z(state.rotation) * self.base)
        }
    }
}

fn ordered(a: EntityId, b: EntityId) -> (EntityId, EntityId) {
    (a.min(b), a.max(b))
}

fn error(e: impetus::ImpetusError) -> JoshuaError {
    JoshuaError::SimulationError(format!("physics: {e}"))
}

fn check_finite(what: &str, values: &[f64; 3]) -> Result<()> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(JoshuaError::InvalidParameter(format!(
            "{what} {values:?} of a physics body is not finite"
        )))
    }
}

/// Split a rotation into one that goes into the shape and a turn about Z that comes after it.
fn split_rotation(rotation: [f64; 3]) -> (DQuat, f64) {
    let [pitch, yaw, roll] = rotation;
    if pitch == 0.0 && yaw == 0.0 {
        (DQuat::IDENTITY, roll)
    } else {
        let turned = DQuat::from_rotation_y(yaw)
            * DQuat::from_rotation_x(pitch)
            * DQuat::from_rotation_z(roll);
        (turned, 0.0)
    }
}

/// Pitch, yaw and roll of a rotation. The inverse of roll first, then pitch, then yaw.
fn euler(rotation: DQuat) -> [f64; 3] {
    let x = rotation * DVec3::X;
    let y = rotation * DVec3::Y;
    let z = rotation * DVec3::Z;
    let pitch = (-z.y).clamp(-1.0, 1.0).asin();
    if z.y.abs() > 1.0 - 1e-12 {
        // Straight up or down: yaw and roll turn about the same axis.
        [pitch, (-x.z).atan2(x.x), 0.0]
    } else {
        [pitch, z.x.atan2(z.z), x.y.atan2(y.y)]
    }
}

fn angle_difference(a: f64, b: f64) -> f64 {
    let turn = std::f64::consts::TAU;
    let difference = (a - b).rem_euclid(turn);
    difference.min(turn - difference)
}

fn collider_desc(
    shape: &ColliderShape,
    material: &PhysicsMaterial,
    base: DQuat,
) -> Result<impetus::ColliderDesc> {
    let bad = |message: String| Err(JoshuaError::InvalidParameter(message));
    let size = |v: f64| v.is_finite() && v > 0.0;
    let factor = |v: f64| v.is_finite() && v >= 0.0;
    if !(factor(material.friction) && factor(material.restitution) && size(material.density)) {
        return bad(format!("bad physics material: {material:?}"));
    }

    let hull = |points: Vec<DVec3>| impetus::ColliderShape::ConvexHull {
        points: points.into_iter().map(|p| (base * p).to_array()).collect(),
    };
    let shape = match shape {
        ColliderShape::Sphere { radius } if size(*radius) => {
            impetus::ColliderShape::Ball { radius: *radius }
        }
        ColliderShape::Box { half_extents } if half_extents.iter().all(|v| size(*v)) => {
            if base == DQuat::IDENTITY {
                impetus::ColliderShape::Box {
                    half_extents: *half_extents,
                }
            } else {
                let h = DVec3::from_array(*half_extents);
                let sign = |i: usize, bit: usize| if i & bit == 0 { -1.0 } else { 1.0 };
                hull(
                    (0..8)
                        .map(|i| h * DVec3::new(sign(i, 1), sign(i, 2), sign(i, 4)))
                        .collect(),
                )
            }
        }
        ColliderShape::Capsule {
            radius,
            half_height,
        } if size(*radius) && factor(*half_height) => {
            // Turning it about its own axis makes no difference.
            if (base * DVec3::Y).dot(DVec3::Y) > 1.0 - 1e-12 {
                impetus::ColliderShape::Capsule {
                    half_height: *half_height,
                    radius: *radius,
                }
            } else {
                hull(capsule_points(*radius, *half_height))
            }
        }
        ColliderShape::ConvexHull { points } => {
            if points.len() < 4 || !points.iter().flatten().all(|v| v.is_finite()) {
                return bad("a convex hull needs at least 4 finite points".into());
            }
            hull(points.iter().map(|p| DVec3::from_array(*p)).collect())
        }
        ColliderShape::TriMesh { mesh } => {
            return bad(format!(
                "impetus does not collide triangle meshes ('{mesh}'): use convex hulls"
            ));
        }
        other => return bad(format!("bad collider size: {other:?}")),
    };
    Ok(impetus::ColliderDesc {
        shape,
        offset: [0.0; 3],
        material: impetus::PhysicsMaterial {
            friction: material.friction,
            restitution: material.restitution,
            density: material.density,
            ..impetus::PhysicsMaterial::default()
        },
        is_sensor: false,
        mass: None,
        collision_layer: u32::MAX,
        collision_mask: u32::MAX,
    })
}

/// Points on the surface of an upright capsule, close enough together to roll.
fn capsule_points(radius: f64, half_height: f64) -> Vec<DVec3> {
    const AROUND: usize = 12;
    const RINGS: usize = 3;
    let mut points = Vec::with_capacity(2 * (AROUND * RINGS + 1));
    for side in [1.0, -1.0] {
        points.push(DVec3::Y * side * (half_height + radius));
        for ring in 0..RINGS {
            let latitude = std::f64::consts::FRAC_PI_2 * ring as f64 / RINGS as f64;
            for step in 0..AROUND {
                let (sin, cos) = (std::f64::consts::TAU * step as f64 / AROUND as f64).sin_cos();
                points.push(DVec3::new(
                    radius * latitude.cos() * cos,
                    side * (half_height + radius * latitude.sin()),
                    radius * latitude.cos() * sin,
                ));
            }
        }
    }
    points
}

#[cfg(test)]
mod tests;
