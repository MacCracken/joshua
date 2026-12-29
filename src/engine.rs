//! Engine bridge — integration with the kiran game engine.
//!
//! Provides types and traits for bridging joshua's game manager layer with
//! kiran's ECS, rendering, and input systems. The `engine` feature enables
//! the concrete kiran integration via [`KiranBridge`].

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::world::EntityId;

// ---------------------------------------------------------------------------
// EngineConfig
// ---------------------------------------------------------------------------

/// Configuration for the engine bridge.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EngineConfig {
    /// Window title (ignored in headless mode).
    pub window_title: String,
    /// Window width in pixels.
    pub window_width: u32,
    /// Window height in pixels.
    pub window_height: u32,
    /// Target render FPS (0 = unlimited).
    pub target_fps: u32,
    /// Whether to enable vsync.
    pub vsync: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window_title: "Joshua".into(),
            window_width: 1280,
            window_height: 720,
            target_fps: 60,
            vsync: true,
        }
    }
}

// ---------------------------------------------------------------------------
// RenderHint
// ---------------------------------------------------------------------------

/// Hints for how an entity should be rendered by the engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum RenderHint {
    /// Render as a 3D mesh.
    Mesh {
        /// Asset path for the mesh.
        asset: String,
    },
    /// Render as a 2D sprite.
    Sprite {
        /// Asset path for the sprite.
        asset: String,
    },
    /// Render as a primitive shape.
    Primitive {
        /// Shape kind (cube, sphere, capsule, etc.).
        shape: String,
        /// Color as [r, g, b, a] in 0.0–1.0 range.
        color: [f32; 4],
    },
    /// Invisible (no rendering).
    Hidden,
}

// ---------------------------------------------------------------------------
// EngineEntityMapping
// ---------------------------------------------------------------------------

/// Maps a joshua entity to its kiran engine counterpart.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EngineEntityMapping {
    /// Joshua entity ID.
    pub joshua_id: EntityId,
    /// Kiran entity index (opaque to joshua).
    pub engine_entity: u64,
    /// Render hint for this entity.
    pub render_hint: Option<RenderHint>,
}

impl EngineEntityMapping {
    /// Create a mapping without a render hint.
    #[must_use]
    pub fn new(joshua_id: EntityId, engine_entity: u64) -> Self {
        Self {
            joshua_id,
            engine_entity,
            render_hint: None,
        }
    }
}

// ---------------------------------------------------------------------------
// EngineBridge trait
// ---------------------------------------------------------------------------

/// Trait for bridging joshua's world to a game engine.
///
/// Implementors translate between joshua's entity model and the engine's
/// native representation (ECS components, render objects, etc.).
pub trait EngineBridge {
    /// Sync a joshua entity to the engine (create or update).
    fn sync_entity(
        &mut self,
        entity: &crate::world::Entity,
        render_hint: Option<&RenderHint>,
    ) -> Result<()>;

    /// Remove an entity from the engine.
    fn remove_entity(&mut self, entity_id: EntityId) -> Result<()>;

    /// Process one frame of engine work (render, input, audio).
    fn process_frame(&mut self) -> Result<()>;

    /// Whether the engine window has been closed / quit requested.
    fn should_quit(&self) -> bool;
}

// ===========================================================================
// Kiran integration (behind `engine` feature)
// ===========================================================================

#[cfg(feature = "engine")]
mod kiran_bridge {
    use std::collections::{HashMap, HashSet};

    use hisab::{Quat, Vec3};
    use kiran::scene::{EntityDef, Name, PrefabDef, Tags, Transform};
    use tracing::{debug, trace, warn};

    use super::*;
    use crate::error::JoshuaError;
    use crate::scene::{EntityTemplate, SceneDefinition, SceneEntity};
    use crate::simulation::SimulationState;
    use crate::world::{Entity, EntityKind, World};

    /// Bidirectional entity mapping between joshua and kiran.
    #[derive(Debug, Clone, Default)]
    pub struct EntityMap {
        joshua_to_kiran: HashMap<EntityId, kiran::Entity>,
        kiran_to_joshua: HashMap<kiran::Entity, EntityId>,
        /// The rotation that joshua last gave to the kiran entity.
        rotations: HashMap<EntityId, Quat>,
    }

    impl EntityMap {
        /// Create an empty entity map.
        #[must_use]
        pub fn new() -> Self {
            Self::default()
        }

        /// Insert a bidirectional mapping.
        ///
        /// Replaces the mappings that either of the two entities had before.
        pub fn insert(&mut self, joshua_id: EntityId, kiran_entity: kiran::Entity) {
            if let Some(old) = self.joshua_to_kiran.insert(joshua_id, kiran_entity) {
                self.kiran_to_joshua.remove(&old);
                self.rotations.remove(&joshua_id);
            }
            if let Some(old) = self.kiran_to_joshua.insert(kiran_entity, joshua_id)
                && old != joshua_id
            {
                self.joshua_to_kiran.remove(&old);
                self.rotations.remove(&old);
            }
        }

        /// Remove a mapping by joshua ID.
        pub fn remove_by_joshua(&mut self, joshua_id: EntityId) -> Option<kiran::Entity> {
            if let Some(ke) = self.joshua_to_kiran.remove(&joshua_id) {
                self.kiran_to_joshua.remove(&ke);
                self.rotations.remove(&joshua_id);
                Some(ke)
            } else {
                None
            }
        }

        /// Look up the kiran entity for a joshua entity.
        #[must_use]
        pub fn get_kiran(&self, joshua_id: EntityId) -> Option<kiran::Entity> {
            self.joshua_to_kiran.get(&joshua_id).copied()
        }

        /// Look up the joshua entity for a kiran entity.
        #[must_use]
        pub fn get_joshua(&self, kiran_entity: kiran::Entity) -> Option<EntityId> {
            self.kiran_to_joshua.get(&kiran_entity).copied()
        }

        /// Number of mapped entities.
        #[must_use]
        pub fn len(&self) -> usize {
            self.joshua_to_kiran.len()
        }

        /// Whether the map is empty.
        #[must_use]
        pub fn is_empty(&self) -> bool {
            self.joshua_to_kiran.is_empty()
        }
    }

    /// Concrete [`EngineBridge`] implementation backed by kiran's ECS.
    ///
    /// Manages a kiran [`World`](kiran::World), mapping joshua entities to
    /// kiran entities with Transform, Name, and Tags components.
    pub struct KiranBridge {
        kiran_world: kiran::World,
        entity_map: EntityMap,
        should_quit: bool,
    }

    impl KiranBridge {
        /// Create a new kiran bridge with a fresh kiran world.
        #[must_use]
        pub fn new() -> Self {
            Self {
                kiran_world: kiran::World::new(),
                entity_map: EntityMap::new(),
                should_quit: false,
            }
        }

        /// Create a bridge wrapping an existing kiran world.
        #[must_use]
        pub fn with_world(kiran_world: kiran::World) -> Self {
            Self {
                kiran_world,
                entity_map: EntityMap::new(),
                should_quit: false,
            }
        }

        /// Immutable access to the underlying kiran world.
        #[must_use]
        pub fn kiran_world(&self) -> &kiran::World {
            &self.kiran_world
        }

        /// Mutable access to the underlying kiran world.
        pub fn kiran_world_mut(&mut self) -> &mut kiran::World {
            &mut self.kiran_world
        }

        /// The entity mapping table.
        #[must_use]
        pub fn entity_map(&self) -> &EntityMap {
            &self.entity_map
        }

        /// Signal that the bridge should quit.
        pub fn request_quit(&mut self) {
            self.should_quit = true;
        }

        /// Sync all entities from a joshua world into kiran.
        ///
        /// Creates new kiran entities for unmapped joshua entities, updates existing ones,
        /// and removes kiran entities whose joshua counterparts no longer exist.
        pub fn sync_world(&mut self, joshua_world: &World) -> Result<()> {
            remove_stale(&mut self.kiran_world, &mut self.entity_map, joshua_world)?;
            for entity in joshua_world.entities() {
                push_entity(&mut self.kiran_world, &mut self.entity_map, entity)?;
            }
            Ok(())
        }

        /// Sync positions from kiran back to joshua.
        ///
        /// Kiran's positions have less precision. A joshua position is only overwritten if
        /// kiran's is a different one, not if it is the same one rounded. Positions that are
        /// not finite are skipped.
        pub fn sync_positions_to_joshua(&self, joshua_world: &mut World) -> Result<()> {
            for (joshua_id, position) in mapped_positions(&self.kiran_world, &self.entity_map) {
                pull_position(joshua_world, joshua_id, position);
            }
            Ok(())
        }
    }

    /// The positions of all mapped kiran entities.
    fn mapped_positions<'a>(
        kiran_world: &'a kiran::World,
        entity_map: &'a EntityMap,
    ) -> impl Iterator<Item = (EntityId, Vec3)> + 'a {
        kiran_world
            .query::<Transform>()
            .into_iter()
            .filter_map(|(ke, transform)| Some((entity_map.get_joshua(ke)?, transform.position)))
    }

    /// Move a joshua entity to where kiran has it.
    fn pull_position(joshua_world: &mut World, joshua_id: EntityId, position: Vec3) {
        let Some(current) = joshua_world.get(joshua_id).map(Entity::position_vec) else {
            return;
        };
        if current.as_vec3() == position {
            return;
        }
        match joshua_world.move_entity(joshua_id, position.as_dvec3()) {
            Ok(()) => trace!(%joshua_id, %position, "synced position from kiran"),
            Err(e) => warn!("position from kiran ignored: {e}"),
        }
    }

    /// Remove kiran entities for despawned joshua entities.
    fn remove_stale(
        kiran_world: &mut kiran::World,
        entity_map: &mut EntityMap,
        joshua_world: &World,
    ) -> Result<()> {
        let stale: Vec<EntityId> = entity_map
            .joshua_to_kiran
            .keys()
            .filter(|id| joshua_world.get(**id).is_none())
            .copied()
            .collect();
        for id in stale {
            remove_entity(kiran_world, entity_map, id)?;
        }
        Ok(())
    }

    fn remove_entity(
        kiran_world: &mut kiran::World,
        entity_map: &mut EntityMap,
        joshua_id: EntityId,
    ) -> Result<()> {
        if let Some(ke) = entity_map.remove_by_joshua(joshua_id) {
            if kiran_world.is_alive(ke) {
                kiran_world
                    .despawn(ke)
                    .map_err(|e| JoshuaError::SimulationError(format!("kiran despawn: {e}")))?;
            }
            debug!(%joshua_id, kiran_id = ke.id(), "removed kiran entity");
        }
        Ok(())
    }

    /// The kiran rotation for a joshua entity: roll first, then pitch, then yaw.
    fn kiran_rotation(entity: &Entity) -> Quat {
        let [pitch, yaw, roll] = entity.rotation.map(|angle| angle as f32);
        let rotation = hisab::transforms::quat_from_euler(pitch, yaw, roll, hisab::EulerOrder::YXZ);
        if rotation.is_finite() {
            rotation
        } else {
            Quat::IDENTITY
        }
    }

    /// Create or update the kiran entity for a joshua entity.
    fn push_entity(
        kiran_world: &mut kiran::World,
        entity_map: &mut EntityMap,
        entity: &Entity,
    ) -> Result<()> {
        let error = |e| JoshuaError::SimulationError(format!("kiran insert component: {e}"));
        let position = entity.position_vec().as_vec3();
        let rotation = kiran_rotation(entity);

        let existing = entity_map.get_kiran(entity.id);
        let ke = match existing.filter(|ke| kiran_world.is_alive(*ke)) {
            Some(ke) => ke,
            None => {
                if let Some(dead) = existing {
                    warn!(joshua_id = %entity.id, kiran_id = dead.id(), "kiran entity is dead, re-creating");
                }
                let ke = kiran_world.spawn();
                entity_map.insert(entity.id, ke);
                debug!(joshua_id = %entity.id, kiran_id = ke.id(), name = %entity.name, "spawned kiran entity");
                ke
            }
        };

        // Keep the scale: joshua has none. Keep the rotation as well, unless joshua has changed
        // it: it is not synced back, so what kiran did to it would be lost.
        let turned = entity_map
            .rotations
            .insert(entity.id, rotation)
            .unwrap_or(Quat::IDENTITY)
            != rotation;
        match kiran_world.get_component_mut::<Transform>(ke) {
            Some(transform) => {
                transform.position = position;
                if turned {
                    transform.rotation = rotation;
                }
            }
            None => kiran_world
                .insert_component(
                    ke,
                    Transform::from_position(position).with_rotation(rotation),
                )
                .map_err(error)?,
        }
        match kiran_world.get_component_mut::<Name>(ke) {
            Some(name) => name.0.clone_from(&entity.name),
            None => kiran_world
                .insert_component(ke, Name(entity.name.clone()))
                .map_err(error)?,
        }
        match kiran_world.get_component_mut::<Tags>(ke) {
            Some(tags) => tags.0.clone_from(&entity.tags),
            None => kiran_world
                .insert_component(ke, Tags(entity.tags.clone()))
                .map_err(error)?,
        }
        Ok(())
    }

    impl Default for KiranBridge {
        fn default() -> Self {
            Self::new()
        }
    }

    impl EngineBridge for KiranBridge {
        fn sync_entity(
            &mut self,
            entity: &Entity,
            _render_hint: Option<&RenderHint>,
        ) -> Result<()> {
            push_entity(&mut self.kiran_world, &mut self.entity_map, entity)
        }

        fn remove_entity(&mut self, entity_id: EntityId) -> Result<()> {
            remove_entity(&mut self.kiran_world, &mut self.entity_map, entity_id)
        }

        fn process_frame(&mut self) -> Result<()> {
            self.kiran_world.increment_tick();
            Ok(())
        }

        fn should_quit(&self) -> bool {
            self.should_quit
        }
    }

    /// A kiran [`System`](kiran::System) that steps the joshua simulation.
    ///
    /// On each run while the simulation is running, it:
    /// 1. Moves joshua entities whose kiran entity was moved since the last run
    /// 2. Steps the joshua simulation by one tick
    /// 3. Creates, updates and removes kiran entities to match the joshua world
    ///
    /// If both sides moved an entity, kiran's position wins. Rotations only go from joshua to
    /// kiran, when they change in joshua.
    ///
    /// One run is one tick, whatever the frame time. For a steady pace, run the scheduler
    /// from a fixed-timestep loop (`while clock.consume_fixed()`) at the tick rate of the
    /// simulation.
    ///
    /// The simulation and entity map are stored as kiran resources, see
    /// [`install`](Self::install).
    pub struct JoshuaSystem {
        name: String,
        /// Where each entity was after the last run, to tell which side has moved it.
        synced: HashMap<EntityId, Vec3>,
    }

    impl JoshuaSystem {
        /// Create a new JoshuaSystem.
        #[must_use]
        pub fn new() -> Self {
            Self {
                name: "joshua_simulation".into(),
                synced: HashMap::new(),
            }
        }

        /// Install the joshua simulation and bridge into a kiran world as resources.
        pub fn install(
            kiran_world: &mut kiran::World,
            simulation: crate::simulation::Simulation,
            bridge_entity_map: EntityMap,
        ) {
            kiran_world.insert_resource(JoshuaSimulationResource { simulation });
            kiran_world.insert_resource(JoshuaBridgeMapResource {
                entity_map: bridge_entity_map,
            });
        }
    }

    impl Default for JoshuaSystem {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Kiran resource wrapper for the joshua simulation.
    pub struct JoshuaSimulationResource {
        /// The joshua simulation.
        pub simulation: crate::simulation::Simulation,
    }

    /// Kiran resource wrapper for the entity map.
    pub struct JoshuaBridgeMapResource {
        /// The bidirectional entity map.
        pub entity_map: EntityMap,
    }

    impl JoshuaSystem {
        /// Make the kiran entities match the joshua world.
        fn push_world(
            &mut self,
            kiran_world: &mut kiran::World,
            entity_map: &mut EntityMap,
            joshua_world: &World,
        ) -> Result<()> {
            remove_stale(kiran_world, entity_map, joshua_world)?;
            self.synced.clear();
            for entity in joshua_world.entities() {
                push_entity(kiran_world, entity_map, entity)?;
                self.synced
                    .insert(entity.id, entity.position_vec().as_vec3());
            }
            Ok(())
        }
    }

    impl kiran::System for JoshuaSystem {
        fn run(&mut self, world: &mut kiran::World) {
            // Take the joshua world and the map out of the resources while they are in use:
            // the kiran world cannot be changed as long as something in it is borrowed.
            let Some(res) = world.get_resource_mut::<JoshuaSimulationResource>() else {
                return;
            };
            if res.simulation.state() != SimulationState::Running {
                return;
            }
            let mut joshua_world = std::mem::take(res.simulation.world_mut());
            let mut entity_map = world
                .get_resource_mut::<JoshuaBridgeMapResource>()
                .map(|res| std::mem::take(&mut res.entity_map));

            if let Some(map) = &entity_map {
                for (id, position) in mapped_positions(world, map) {
                    // Without an entry, the entity was mapped by hand and not synced yet.
                    // There is no telling who moved it: joshua's position counts.
                    if self.synced.get(&id).is_some_and(|last| *last != position) {
                        pull_position(&mut joshua_world, id, position);
                    }
                }
            }

            if let Some(res) = world.get_resource_mut::<JoshuaSimulationResource>() {
                std::mem::swap(res.simulation.world_mut(), &mut joshua_world);
                match res.simulation.step() {
                    Ok(result) => trace!(
                        tick = result.tick,
                        sim_time = result.sim_time,
                        "joshua tick via kiran system"
                    ),
                    Err(e) => warn!("joshua simulation step failed: {e}"),
                }
                std::mem::swap(res.simulation.world_mut(), &mut joshua_world);
            }

            if let Some(map) = &mut entity_map
                && let Err(e) = self.push_world(world, map, &joshua_world)
            {
                warn!("sync from joshua to kiran failed: {e}");
            }

            if let Some(res) = world.get_resource_mut::<JoshuaSimulationResource>() {
                *res.simulation.world_mut() = joshua_world;
            }
            if let Some(map) = entity_map
                && let Some(res) = world.get_resource_mut::<JoshuaBridgeMapResource>()
            {
                res.entity_map = map;
            }
        }

        fn stage(&self) -> kiran::SystemStage {
            kiran::SystemStage::GameLogic
        }

        fn name(&self) -> &str {
            &self.name
        }
    }

    // -----------------------------------------------------------------------
    // Scene conversion
    // -----------------------------------------------------------------------

    /// The tags that stand for an entity kind in a kiran scene, which has no kinds.
    const KIND_TAGS: [(&str, EntityKind); 4] = [
        ("npc", EntityKind::Npc),
        ("player", EntityKind::Player),
        ("trigger", EntityKind::Trigger),
        ("projectile", EntityKind::Projectile),
    ];

    /// Infer a joshua entity kind from kiran tags.
    fn kind_from_tags(tags: &[String]) -> EntityKind {
        KIND_TAGS
            .iter()
            .find(|(tag, _)| tags.iter().any(|t| t == tag))
            .map_or(EntityKind::Prop, |(_, kind)| kind.clone())
    }

    /// Tags with the one for the kind added, so that `kind_from_tags` finds it.
    fn tags_with_kind(tags: &[String], kind: &EntityKind) -> Vec<String> {
        let mut tags = tags.to_vec();
        if kind_from_tags(&tags) != *kind
            && let Some((tag, _)) = KIND_TAGS.iter().find(|(_, k)| k == kind)
        {
            tags.push((*tag).to_owned());
        }
        tags
    }

    /// Convert a joshua [`SceneDefinition`] to a
    /// kiran [`SceneDefinition`](kiran::scene::SceneDefinition).
    ///
    /// The entity kind becomes a tag (`npc`, `player`, `trigger` or `projectile`). Custom
    /// kinds, rotations, the active flag, properties, NPC configurations and the seed are
    /// lost: kiran's format has no place for them.
    #[must_use]
    pub fn to_kiran_scene(joshua_scene: &SceneDefinition) -> kiran::scene::SceneDefinition {
        let entities = joshua_scene
            .entities
            .iter()
            .map(|se| EntityDef {
                name: se.name.clone(),
                position: se.position.map(|v| v as f32),
                light_intensity: None,
                // With a template, the kind comes from there.
                tags: match se.template {
                    Some(_) => se.tags.clone(),
                    None => tags_with_kind(&se.tags, &se.kind),
                },
                material: None,
                children: Vec::new(),
                prefab: se.template.clone(),
                sound: None,
                physics: None,
            })
            .collect();

        let prefabs = joshua_scene
            .templates
            .iter()
            .map(|t| PrefabDef {
                name: t.name.clone(),
                position: [0.0; 3],
                light_intensity: None,
                tags: tags_with_kind(&t.tags, &t.kind),
                material: None,
            })
            .collect();

        kiran::scene::SceneDefinition {
            name: joshua_scene.name.clone(),
            description: joshua_scene.description.clone(),
            prefabs,
            entities,
        }
    }

    /// Convert a kiran [`SceneDefinition`](kiran::scene::SceneDefinition) to a
    /// joshua [`SceneDefinition`].
    ///
    /// The entity kind is inferred from the tags, see [`to_kiran_scene`]. Child entities
    /// become entities of their own, after their parent and at their world position. Lights,
    /// materials, sounds and physics bodies are lost: joshua's format has no place for them.
    #[must_use]
    pub fn from_kiran_scene(kiran_scene: &kiran::scene::SceneDefinition) -> SceneDefinition {
        let mut scene = SceneDefinition::new(kiran_scene.name.clone());
        scene.description.clone_from(&kiran_scene.description);

        let mut names = HashSet::new();
        for prefab in &kiran_scene.prefabs {
            // Kiran uses the first one with a name.
            if names.insert(prefab.name.as_str()) {
                let mut template =
                    EntityTemplate::new(prefab.name.clone(), kind_from_tags(&prefab.tags));
                template.tags.clone_from(&prefab.tags);
                scene.templates.push(template);
            }
        }

        // Not recursive: the nesting depth is up to whoever wrote the scene.
        let mut pending: Vec<(&EntityDef, [f64; 3])> = kiran_scene
            .entities
            .iter()
            .rev()
            .map(|def| (def, [0.0; 3]))
            .collect();
        while let Some((def, origin)) = pending.pop() {
            let prefab = def
                .prefab
                .as_ref()
                .and_then(|name| kiran_scene.prefabs.iter().find(|p| p.name == *name));
            // In kiran, the origin counts as "not set" if there is a prefab.
            let local = match prefab {
                Some(prefab) if def.position == [0.0; 3] => prefab.position,
                _ => def.position,
            };
            let position = std::array::from_fn(|i| origin[i] + f64::from(local[i]));

            let mut tags = def.tags.clone();
            let mut template = None;
            let mut kind = kind_from_tags(&tags);
            if let Some(prefab) = prefab {
                let mut merged = prefab.tags.clone();
                merged.extend(tags.iter().cloned());
                kind = kind_from_tags(&merged);
                // A template decides the kind. If the entity's own tags make it something
                // else, write out what it would have inherited.
                if kind == kind_from_tags(&prefab.tags) {
                    template = Some(prefab.name.clone());
                } else {
                    tags = merged;
                }
            }

            let mut entity = SceneEntity::new(def.name.clone(), kind).with_position(position);
            entity.tags = tags;
            entity.template = template;
            scene.entities.push(entity);
            pending.extend(def.children.iter().rev().map(|child| (child, position)));
        }
        scene
    }
}

// Re-export kiran integration types when the feature is enabled.
#[cfg(feature = "engine")]
pub use kiran_bridge::{
    EntityMap, JoshuaBridgeMapResource, JoshuaSimulationResource, JoshuaSystem, KiranBridge,
    from_kiran_scene, to_kiran_scene,
};

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_config_serde_roundtrip() {
        let cfg = EngineConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: EngineConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.window_width, 1280);
        assert!(back.vsync);
    }

    #[test]
    fn render_hint_serde_roundtrip() {
        let hints = vec![
            RenderHint::Mesh {
                asset: "model.glb".into(),
            },
            RenderHint::Sprite {
                asset: "sprite.png".into(),
            },
            RenderHint::Primitive {
                shape: "cube".into(),
                color: [1.0, 0.0, 0.0, 1.0],
            },
            RenderHint::Hidden,
        ];
        for hint in hints {
            let json = serde_json::to_string(&hint).unwrap();
            let _back: RenderHint = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn engine_entity_mapping_serde_roundtrip() {
        let mapping = EngineEntityMapping {
            joshua_id: EntityId::new(),
            engine_entity: 42,
            render_hint: Some(RenderHint::Hidden),
        };
        let json = serde_json::to_string(&mapping).unwrap();
        let back: EngineEntityMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(back.engine_entity, 42);
    }
}

#[cfg(all(test, feature = "engine"))]
mod kiran_tests {
    use super::*;
    use crate::world::{Entity, EntityKind, World};
    use kiran::System;

    #[test]
    fn entity_map_bidirectional() {
        let mut map = EntityMap::new();
        assert!(map.is_empty());

        let jid = EntityId::new();
        let ke = kiran::Entity::new(1, 0);
        map.insert(jid, ke);

        assert_eq!(map.len(), 1);
        assert_eq!(map.get_kiran(jid), Some(ke));
        assert_eq!(map.get_joshua(ke), Some(jid));

        let removed = map.remove_by_joshua(jid);
        assert_eq!(removed, Some(ke));
        assert!(map.is_empty());
    }

    #[test]
    fn kiran_bridge_spawn_and_sync() {
        let mut bridge = KiranBridge::new();

        // Spawn a joshua entity into kiran.
        let mut entity = Entity::new("test_npc", EntityKind::Npc);
        entity.position = [1.0, 2.0, 3.0];
        entity.tags.push("npc".into());

        bridge.sync_entity(&entity, None).unwrap();
        assert_eq!(bridge.entity_map().len(), 1);

        // Verify kiran has the entity with correct components.
        let ke = bridge.entity_map().get_kiran(entity.id).unwrap();
        assert!(bridge.kiran_world().is_alive(ke));

        let transform = bridge
            .kiran_world()
            .get_component::<kiran::scene::Transform>(ke)
            .unwrap();
        assert!((transform.position.x - 1.0).abs() < f32::EPSILON);
        assert!((transform.position.y - 2.0).abs() < f32::EPSILON);
        assert!((transform.position.z - 3.0).abs() < f32::EPSILON);

        let name = bridge
            .kiran_world()
            .get_component::<kiran::scene::Name>(ke)
            .unwrap();
        assert_eq!(name.0, "test_npc");

        let tags = bridge
            .kiran_world()
            .get_component::<kiran::scene::Tags>(ke)
            .unwrap();
        assert!(tags.0.contains(&"npc".to_string()));
    }

    #[test]
    fn kiran_bridge_update_existing() {
        let mut bridge = KiranBridge::new();

        let mut entity = Entity::new("mover", EntityKind::Npc);
        entity.position = [0.0; 3];
        bridge.sync_entity(&entity, None).unwrap();

        // Update position and re-sync.
        entity.position = [10.0, 20.0, 30.0];
        bridge.sync_entity(&entity, None).unwrap();

        // Should still be 1 entity, but with updated position.
        assert_eq!(bridge.entity_map().len(), 1);
        let ke = bridge.entity_map().get_kiran(entity.id).unwrap();
        let transform = bridge
            .kiran_world()
            .get_component::<kiran::scene::Transform>(ke)
            .unwrap();
        assert!((transform.position.x - 10.0).abs() < f32::EPSILON);
    }

    #[test]
    fn kiran_bridge_remove() {
        let mut bridge = KiranBridge::new();

        let entity = Entity::new("removable", EntityKind::Prop);
        bridge.sync_entity(&entity, None).unwrap();
        assert_eq!(bridge.entity_map().len(), 1);

        bridge.remove_entity(entity.id).unwrap();
        assert!(bridge.entity_map().is_empty());
    }

    #[test]
    fn kiran_bridge_sync_world() {
        let mut bridge = KiranBridge::new();
        let mut joshua_world = World::new();

        let mut e1 = Entity::new("a", EntityKind::Npc);
        e1.position = [1.0, 0.0, 0.0];
        let id1 = e1.id;
        joshua_world.spawn(e1);

        let mut e2 = Entity::new("b", EntityKind::Prop);
        e2.position = [5.0, 0.0, 0.0];
        let id2 = e2.id;
        joshua_world.spawn(e2);

        bridge.sync_world(&joshua_world).unwrap();
        assert_eq!(bridge.entity_map().len(), 2);

        // Remove one from joshua and re-sync.
        joshua_world.despawn(id2);
        bridge.sync_world(&joshua_world).unwrap();
        assert_eq!(bridge.entity_map().len(), 1);
        assert!(bridge.entity_map().get_kiran(id1).is_some());
        assert!(bridge.entity_map().get_kiran(id2).is_none());
    }

    #[test]
    fn kiran_bridge_sync_positions_to_joshua() {
        let mut bridge = KiranBridge::new();
        let mut joshua_world = World::new();

        let entity = Entity::new("synced", EntityKind::Npc);
        let eid = entity.id;
        joshua_world.spawn(entity);

        bridge.sync_world(&joshua_world).unwrap();

        // Modify position in kiran.
        let ke = bridge.entity_map().get_kiran(eid).unwrap();
        bridge
            .kiran_world_mut()
            .get_component_mut::<kiran::scene::Transform>(ke)
            .unwrap()
            .position = hisab::Vec3::new(99.0, 88.0, 77.0);

        // Sync back to joshua.
        bridge.sync_positions_to_joshua(&mut joshua_world).unwrap();

        let je = joshua_world.get(eid).unwrap();
        assert!((je.position[0] - 99.0).abs() < 0.01);
        assert!((je.position[1] - 88.0).abs() < 0.01);
        assert!((je.position[2] - 77.0).abs() < 0.01);
    }

    #[test]
    fn kiran_bridge_process_frame() {
        let mut bridge = KiranBridge::new();
        let tick_before = bridge.kiran_world().tick();
        bridge.process_frame().unwrap();
        assert_eq!(bridge.kiran_world().tick(), tick_before + 1);
    }

    #[test]
    fn kiran_bridge_should_quit() {
        let mut bridge = KiranBridge::new();
        assert!(!bridge.should_quit());
        bridge.request_quit();
        assert!(bridge.should_quit());
    }

    #[test]
    fn scene_conversion_roundtrip() {
        let joshua_scene = crate::scene::SceneDefinition {
            name: "test".into(),
            description: "a test scene".into(),
            seed: None,
            templates: vec![crate::scene::EntityTemplate {
                name: "guard".into(),
                kind: EntityKind::Npc,
                tags: vec!["hostile".into()],
                properties: std::collections::HashMap::new(),
                npc: None,
            }],
            entities: vec![
                crate::scene::SceneEntity::new("chair", EntityKind::Prop)
                    .with_position([1.0, 2.0, 3.0]),
                crate::scene::SceneEntity::new("npc1", EntityKind::Npc),
            ],
        };

        let kiran_scene = to_kiran_scene(&joshua_scene);
        assert_eq!(kiran_scene.name, "test");
        assert_eq!(kiran_scene.entities.len(), 2);
        assert_eq!(kiran_scene.prefabs.len(), 1);
        assert_eq!(kiran_scene.entities[0].name, "chair");
        assert!((kiran_scene.entities[0].position[0] - 1.0).abs() < f32::EPSILON);

        let back = from_kiran_scene(&kiran_scene);
        assert_eq!(back.name, "test");
        assert_eq!(back.entities.len(), 2);
        assert_eq!(back.templates.len(), 1);
    }

    #[test]
    fn joshua_system_creation() {
        let sys = JoshuaSystem::new();
        assert_eq!(sys.name(), "joshua_simulation");
        assert_eq!(sys.stage(), kiran::SystemStage::GameLogic);
    }

    #[test]
    fn joshua_system_install_and_run() {
        let mut kiran_world = kiran::World::new();
        kiran_world.insert_resource(kiran::GameClock::with_timestep(1.0 / 60.0));

        let cfg = crate::SimulationConfig::new().with_max_ticks(Some(5));
        let mut sim = crate::Simulation::new(cfg).unwrap();
        sim.start().unwrap();

        JoshuaSystem::install(&mut kiran_world, sim, EntityMap::new());

        let mut sys = JoshuaSystem::new();

        // Run 3 ticks.
        for _ in 0..3 {
            kiran::System::run(&mut sys, &mut kiran_world);
        }

        let sim_res = kiran_world
            .get_resource::<JoshuaSimulationResource>()
            .unwrap();
        assert_eq!(sim_res.simulation.tick_count(), 3);
    }

    #[test]
    fn rotation_is_only_pushed_when_it_changes() {
        let mut bridge = KiranBridge::new();
        let mut entity = Entity::new("wheel", EntityKind::Prop);
        bridge.sync_entity(&entity, None).unwrap();
        let ke = bridge.entity_map().get_kiran(entity.id).unwrap();

        // Kiran turns it, and joshua moves it.
        let by_kiran = hisab::Quat::from_rotation_x(1.0);
        bridge
            .kiran_world_mut()
            .get_component_mut::<kiran::scene::Transform>(ke)
            .unwrap()
            .rotation = by_kiran;
        entity.position = [1.0, 0.0, 0.0];
        bridge.sync_entity(&entity, None).unwrap();
        let rotation = |bridge: &KiranBridge| {
            bridge
                .kiran_world()
                .get_component::<kiran::scene::Transform>(ke)
                .unwrap()
                .rotation
        };
        assert_eq!(rotation(&bridge), by_kiran);

        // Joshua turns it.
        entity.rotation = [0.5, 0.0, 0.0];
        bridge.sync_entity(&entity, None).unwrap();
        assert!(rotation(&bridge).angle_between(hisab::Quat::from_rotation_x(0.5)) < 1e-3);
    }

    #[test]
    fn system_removes_despawned_and_ignores_nan() {
        let mut sim = crate::Simulation::with_defaults().unwrap();
        let gone = sim.spawn(Entity::new("gone", EntityKind::Prop));
        let stays = sim.spawn(Entity::new("stays", EntityKind::Prop));
        sim.start().unwrap();
        let mut world = kiran::World::new();
        JoshuaSystem::install(&mut world, sim, EntityMap::new());
        let mut system = JoshuaSystem::new();
        system.run(&mut world);
        assert_eq!(world.entity_count(), 2);

        let map = &world
            .get_resource::<JoshuaBridgeMapResource>()
            .unwrap()
            .entity_map;
        let ke = map.get_kiran(stays).unwrap();
        world
            .get_component_mut::<kiran::scene::Transform>(ke)
            .unwrap()
            .position = hisab::Vec3::NAN;
        let res = world
            .get_resource_mut::<JoshuaSimulationResource>()
            .unwrap();
        res.simulation.despawn(gone);
        system.run(&mut world);

        assert_eq!(world.entity_count(), 1);
        let res = world.get_resource::<JoshuaSimulationResource>().unwrap();
        let entity = res.simulation.world().get(stays).unwrap();
        assert_eq!(entity.position, [0.0; 3]);
        let transform = world.get_component::<kiran::scene::Transform>(ke).unwrap();
        assert_eq!(transform.position, hisab::Vec3::ZERO);
    }

    #[test]
    fn own_tags_can_override_the_kind_of_a_prefab() {
        let scene = kiran::scene::load_scene(
            r#"
            name = "s"
            [[prefabs]]
            name = "human"
            position = [7.0, 0.0, 0.0]
            tags = ["warm"]
            [[entities]]
            name = "guard"
            prefab = "human"
            tags = ["npc"]
            [[entities]]
            name = "statue"
            prefab = "human"
            "#,
        )
        .unwrap();
        let scene = from_kiran_scene(&scene);
        scene.validate().unwrap();
        let mut world = World::new();
        scene.spawn_into(&mut world).unwrap();
        let spawned: Vec<_> = world.entities().collect();
        assert_eq!(spawned[0].kind, EntityKind::Npc);
        assert_eq!(spawned[1].kind, EntityKind::Prop);
        for entity in spawned {
            assert!(entity.has_tag("warm"));
            assert_eq!(entity.position[0], 7.0);
        }
    }
}
