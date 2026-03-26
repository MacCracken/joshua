//! Physics bridge — integration with the impetus physics engine.
//!
//! Provides types for describing rigid bodies, colliders, and forces within
//! joshua's entity model. The `physics` feature enables the concrete impetus
//! integration.

use serde::{Deserialize, Serialize};

use crate::world::EntityId;

// ---------------------------------------------------------------------------
// BodyType
// ---------------------------------------------------------------------------

/// Type of physics body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum BodyType {
    /// Affected by forces and collisions.
    Dynamic,
    /// Not affected by forces, but participates in collisions.
    Kinematic,
    /// Never moves — infinite mass.
    Static,
}

// ---------------------------------------------------------------------------
// ColliderShape
// ---------------------------------------------------------------------------

/// Shape of a physics collider.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ColliderShape {
    /// A sphere with the given radius.
    Sphere {
        /// Radius.
        radius: f64,
    },
    /// An axis-aligned box with half-extents.
    Box {
        /// Half-extent on each axis.
        half_extents: [f64; 3],
    },
    /// A capsule along the Y axis.
    Capsule {
        /// Radius.
        radius: f64,
        /// Half-height (not including caps).
        half_height: f64,
    },
    /// A convex hull from a set of points.
    ConvexHull {
        /// Points defining the hull.
        points: Vec<[f64; 3]>,
    },
    /// A triangle mesh (static only).
    TriMesh {
        /// Asset path or mesh identifier.
        mesh: String,
    },
}

// ---------------------------------------------------------------------------
// PhysicsMaterial
// ---------------------------------------------------------------------------

/// Material properties for a physics collider.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PhysicsMaterial {
    /// Friction coefficient (0.0 = frictionless, 1.0 = high friction).
    pub friction: f64,
    /// Restitution / bounciness (0.0 = no bounce, 1.0 = perfect bounce).
    pub restitution: f64,
    /// Density (kg/m³). Used to compute mass from volume.
    pub density: f64,
}

impl Default for PhysicsMaterial {
    fn default() -> Self {
        Self {
            friction: 0.5,
            restitution: 0.3,
            density: 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// RigidBodyDesc
// ---------------------------------------------------------------------------

/// Description for creating a rigid body attached to a joshua entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RigidBodyDesc {
    /// The joshua entity this body belongs to.
    pub entity_id: EntityId,
    /// Body type.
    pub body_type: BodyType,
    /// Collider shape.
    pub shape: ColliderShape,
    /// Physics material.
    pub material: PhysicsMaterial,
    /// Initial linear velocity.
    #[serde(default)]
    pub linear_velocity: [f64; 3],
    /// Initial angular velocity.
    #[serde(default)]
    pub angular_velocity: [f64; 3],
    /// Whether gravity applies to this body.
    #[serde(default = "default_true")]
    pub gravity_enabled: bool,
}

fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// PhysicsEvent
// ---------------------------------------------------------------------------

/// Events from the physics simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PhysicsEvent {
    /// Two entities started colliding.
    CollisionStarted {
        /// First entity.
        entity_a: EntityId,
        /// Second entity.
        entity_b: EntityId,
        /// Contact point in world space.
        contact_point: [f64; 3],
        /// Contact normal.
        normal: [f64; 3],
    },
    /// Two entities stopped colliding.
    CollisionEnded {
        /// First entity.
        entity_a: EntityId,
        /// Second entity.
        entity_b: EntityId,
    },
}

// ---------------------------------------------------------------------------
// PhysicsConfig
// ---------------------------------------------------------------------------

/// Configuration for the physics simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PhysicsConfig {
    /// Gravity vector.
    pub gravity: [f64; 3],
    /// Number of solver iterations per step.
    pub solver_iterations: u32,
    /// Physics sub-steps per simulation tick.
    pub substeps: u32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            gravity: [0.0, -9.81, 0.0],
            solver_iterations: 8,
            substeps: 1,
        }
    }
}

// ---------------------------------------------------------------------------
// PhysicsBridge trait
// ---------------------------------------------------------------------------

/// Trait for bridging joshua's entities to a physics engine.
///
/// Implementors translate between joshua's entity model and the physics engine's
/// native body/collider representation.
pub trait PhysicsBridge {
    /// Add a rigid body for a joshua entity.
    fn add_body(&mut self, desc: &RigidBodyDesc) -> crate::error::Result<()>;

    /// Remove a body for a joshua entity.
    fn remove_body(&mut self, entity_id: EntityId) -> crate::error::Result<()>;

    /// Apply a force to an entity's body.
    fn apply_force(&mut self, entity_id: EntityId, force: [f64; 3]) -> crate::error::Result<()>;

    /// Apply an impulse to an entity's body.
    fn apply_impulse(&mut self, entity_id: EntityId, impulse: [f64; 3])
    -> crate::error::Result<()>;

    /// Step the physics simulation by dt seconds.
    /// Returns physics events (collisions, etc.).
    fn step(&mut self, dt: f64) -> crate::error::Result<Vec<PhysicsEvent>>;

    /// Sync physics body positions back to joshua entities.
    fn sync_to_world(&self, world: &mut crate::world::World) -> crate::error::Result<()>;
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_type_serde_roundtrip() {
        for bt in [BodyType::Dynamic, BodyType::Kinematic, BodyType::Static] {
            let json = serde_json::to_string(&bt).unwrap();
            let back: BodyType = serde_json::from_str(&json).unwrap();
            assert_eq!(bt, back);
        }
    }

    #[test]
    fn collider_shape_serde_roundtrip() {
        let shapes = vec![
            ColliderShape::Sphere { radius: 1.0 },
            ColliderShape::Box {
                half_extents: [1.0, 2.0, 3.0],
            },
            ColliderShape::Capsule {
                radius: 0.5,
                half_height: 1.0,
            },
            ColliderShape::ConvexHull {
                points: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            },
            ColliderShape::TriMesh {
                mesh: "level.glb".into(),
            },
        ];
        for shape in shapes {
            let json = serde_json::to_string(&shape).unwrap();
            let _back: ColliderShape = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn physics_material_serde_roundtrip() {
        let mat = PhysicsMaterial::default();
        let json = serde_json::to_string(&mat).unwrap();
        let back: PhysicsMaterial = serde_json::from_str(&json).unwrap();
        assert!((back.friction - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn rigid_body_desc_serde_roundtrip() {
        let desc = RigidBodyDesc {
            entity_id: EntityId::new(),
            body_type: BodyType::Dynamic,
            shape: ColliderShape::Sphere { radius: 1.0 },
            material: PhysicsMaterial::default(),
            linear_velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
            gravity_enabled: true,
        };
        let json = serde_json::to_string(&desc).unwrap();
        let back: RigidBodyDesc = serde_json::from_str(&json).unwrap();
        assert_eq!(back.body_type, BodyType::Dynamic);
        assert!(back.gravity_enabled);
    }

    #[test]
    fn physics_event_serde_roundtrip() {
        let events = vec![
            PhysicsEvent::CollisionStarted {
                entity_a: EntityId::new(),
                entity_b: EntityId::new(),
                contact_point: [1.0, 2.0, 3.0],
                normal: [0.0, 1.0, 0.0],
            },
            PhysicsEvent::CollisionEnded {
                entity_a: EntityId::new(),
                entity_b: EntityId::new(),
            },
        ];
        for event in events {
            let json = serde_json::to_string(&event).unwrap();
            let _back: PhysicsEvent = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn physics_config_serde_roundtrip() {
        let cfg = PhysicsConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: PhysicsConfig = serde_json::from_str(&json).unwrap();
        assert!((back.gravity[1] - (-9.81)).abs() < 1e-10);
        assert_eq!(back.solver_iterations, 8);
    }
}
