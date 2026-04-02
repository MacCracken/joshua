//! Engine bridge — integration with the kiran game engine.
//!
//! Provides types and traits for bridging joshua's game manager layer with
//! kiran's ECS, rendering, and input systems. The `engine` feature enables
//! the concrete kiran integration via [`KiranBridge`].

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::{debug, trace, warn};

use crate::error::{JoshuaError, Result};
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
    use super::*;
    use hisab::Vec3;

    /// Bidirectional entity mapping between joshua and kiran.
    #[derive(Debug, Clone, Default)]
    pub struct EntityMap {
        joshua_to_kiran: HashMap<EntityId, kiran::Entity>,
        kiran_to_joshua: HashMap<kiran::Entity, EntityId>,
    }

    impl EntityMap {
        /// Create an empty entity map.
        #[must_use]
        pub fn new() -> Self {
            Self::default()
        }

        /// Insert a bidirectional mapping.
        pub fn insert(&mut self, joshua_id: EntityId, kiran_entity: kiran::Entity) {
            self.joshua_to_kiran.insert(joshua_id, kiran_entity);
            self.kiran_to_joshua.insert(kiran_entity, joshua_id);
        }

        /// Remove a mapping by joshua ID.
        pub fn remove_by_joshua(&mut self, joshua_id: EntityId) -> Option<kiran::Entity> {
            if let Some(ke) = self.joshua_to_kiran.remove(&joshua_id) {
                self.kiran_to_joshua.remove(&ke);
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
        /// Creates new kiran entities for unmapped joshua entities, updates
        /// positions for existing ones, and removes kiran entities whose
        /// joshua counterparts no longer exist.
        pub fn sync_world(&mut self, joshua_world: &crate::world::World) -> Result<()> {
            // Collect current joshua entity IDs.
            let joshua_ids: std::collections::HashSet<EntityId> =
                joshua_world.entities().map(|e| e.id).collect();

            // Remove kiran entities for despawned joshua entities.
            let stale: Vec<EntityId> = self
                .entity_map
                .joshua_to_kiran
                .keys()
                .filter(|id| !joshua_ids.contains(id))
                .copied()
                .collect();

            for id in stale {
                self.remove_entity(id)?;
            }

            // Sync each joshua entity.
            for entity in joshua_world.entities() {
                self.sync_entity(entity, None)?;
            }

            Ok(())
        }

        /// Sync positions from kiran back to joshua.
        ///
        /// Reads Transform components from kiran entities and writes the
        /// positions back to the corresponding joshua entities.
        pub fn sync_positions_to_joshua(
            &self,
            joshua_world: &mut crate::world::World,
        ) -> Result<()> {
            let transforms: Vec<(kiran::Entity, kiran::scene::Transform)> = self
                .kiran_world
                .query::<kiran::scene::Transform>()
                .into_iter()
                .map(|(e, t)| (e, t.clone()))
                .collect();

            for (kiran_entity, transform) in transforms {
                if let Some(joshua_id) = self.entity_map.get_joshua(kiran_entity)
                    && let Some(joshua_entity) = joshua_world.get_mut(joshua_id)
                {
                    joshua_entity.position = [
                        f64::from(transform.position.x),
                        f64::from(transform.position.y),
                        f64::from(transform.position.z),
                    ];
                    trace!(
                        joshua_id = %joshua_id,
                        pos = ?joshua_entity.position,
                        "synced position from kiran"
                    );
                }
            }
            Ok(())
        }

        /// Convert a joshua position `[f64; 3]` to a kiran `Vec3` (f32).
        #[must_use]
        fn to_kiran_pos(pos: &[f64; 3]) -> Vec3 {
            Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32)
        }
    }

    impl Default for KiranBridge {
        fn default() -> Self {
            Self::new()
        }
    }

    impl EngineBridge for KiranBridge {
        fn sync_entity(
            &mut self,
            entity: &crate::world::Entity,
            _render_hint: Option<&RenderHint>,
        ) -> Result<()> {
            let kiran_pos = Self::to_kiran_pos(&entity.position);
            let transform = kiran::scene::Transform::from_position(kiran_pos);

            if let Some(ke) = self.entity_map.get_kiran(entity.id) {
                // Update existing kiran entity.
                if !self.kiran_world.is_alive(ke) {
                    warn!(
                        joshua_id = %entity.id,
                        kiran_id = ke.id(),
                        "kiran entity is dead, re-creating"
                    );
                    self.entity_map.remove_by_joshua(entity.id);
                    // Fall through to create below.
                } else {
                    // Update transform.
                    if let Some(t) = self
                        .kiran_world
                        .get_component_mut::<kiran::scene::Transform>(ke)
                    {
                        t.position = kiran_pos;
                    }
                    // Update name.
                    if let Some(n) = self.kiran_world.get_component_mut::<kiran::scene::Name>(ke) {
                        n.0.clone_from(&entity.name);
                    }
                    // Update tags.
                    if let Some(tags) = self.kiran_world.get_component_mut::<kiran::scene::Tags>(ke)
                    {
                        tags.0.clone_from(&entity.tags);
                    }
                    trace!(
                        joshua_id = %entity.id,
                        kiran_id = ke.id(),
                        "updated kiran entity"
                    );
                    return Ok(());
                }
            }

            // Create new kiran entity.
            let ke = self.kiran_world.spawn();
            self.kiran_world
                .insert_component(ke, transform)
                .map_err(|e| {
                    JoshuaError::SimulationError(format!("kiran insert transform: {e}"))
                })?;
            self.kiran_world
                .insert_component(ke, kiran::scene::Name(entity.name.clone()))
                .map_err(|e| JoshuaError::SimulationError(format!("kiran insert name: {e}")))?;
            self.kiran_world
                .insert_component(ke, kiran::scene::Tags(entity.tags.clone()))
                .map_err(|e| JoshuaError::SimulationError(format!("kiran insert tags: {e}")))?;

            self.entity_map.insert(entity.id, ke);
            debug!(
                joshua_id = %entity.id,
                kiran_id = ke.id(),
                name = %entity.name,
                "spawned kiran entity"
            );

            Ok(())
        }

        fn remove_entity(&mut self, entity_id: EntityId) -> Result<()> {
            if let Some(ke) = self.entity_map.remove_by_joshua(entity_id) {
                if self.kiran_world.is_alive(ke) {
                    self.kiran_world
                        .despawn(ke)
                        .map_err(|e| JoshuaError::SimulationError(format!("kiran despawn: {e}")))?;
                }
                debug!(
                    joshua_id = %entity_id,
                    kiran_id = ke.id(),
                    "removed kiran entity"
                );
            }
            Ok(())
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
    /// On each run, it:
    /// 1. Reads the kiran `GameClock` resource for dt
    /// 2. Steps the joshua simulation
    /// 3. Syncs entity positions between joshua and kiran worlds
    ///
    /// The simulation and bridge are stored as kiran resources.
    pub struct JoshuaSystem {
        name: String,
    }

    impl JoshuaSystem {
        /// Create a new JoshuaSystem.
        #[must_use]
        pub fn new() -> Self {
            Self {
                name: "joshua_simulation".into(),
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

    impl kiran::System for JoshuaSystem {
        fn run(&mut self, world: &mut kiran::World) {
            // Read clock dt.
            let dt = world
                .get_resource::<kiran::GameClock>()
                .map(|c| c.delta)
                .unwrap_or(1.0 / 60.0);

            // Step the simulation if running.
            let step_result = {
                let Some(sim_res) = world.get_resource_mut::<JoshuaSimulationResource>() else {
                    return;
                };
                let sim = &mut sim_res.simulation;
                if sim.state() != crate::simulation::SimulationState::Running {
                    return;
                }
                sim.step()
            };

            match step_result {
                Ok(result) => {
                    trace!(
                        tick = result.tick,
                        sim_time = result.sim_time,
                        dt,
                        "joshua tick via kiran system"
                    );
                }
                Err(e) => {
                    warn!("joshua simulation step failed: {e}");
                }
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

    /// Convert a joshua [`SceneDefinition`](crate::scene::SceneDefinition) to a
    /// kiran [`SceneDefinition`](kiran::scene::SceneDefinition).
    pub fn to_kiran_scene(
        joshua_scene: &crate::scene::SceneDefinition,
    ) -> kiran::scene::SceneDefinition {
        let entities = joshua_scene
            .entities
            .iter()
            .map(|se| kiran::scene::EntityDef {
                name: se.name.clone(),
                position: [
                    se.position[0] as f32,
                    se.position[1] as f32,
                    se.position[2] as f32,
                ],
                light_intensity: None,
                tags: se.tags.clone(),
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
            .map(|t| kiran::scene::PrefabDef {
                name: t.name.clone(),
                position: [0.0; 3],
                light_intensity: None,
                tags: t.tags.clone(),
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
    /// joshua [`SceneDefinition`](crate::scene::SceneDefinition).
    pub fn from_kiran_scene(
        kiran_scene: &kiran::scene::SceneDefinition,
    ) -> crate::scene::SceneDefinition {
        let entities = kiran_scene
            .entities
            .iter()
            .map(|ed| crate::scene::SceneEntity::new(ed.name.clone(), infer_kind(ed)))
            .collect();

        let templates = kiran_scene
            .prefabs
            .iter()
            .map(|pd| crate::scene::EntityTemplate {
                name: pd.name.clone(),
                kind: crate::world::EntityKind::Prop,
                tags: pd.tags.clone(),
                properties: std::collections::HashMap::new(),
                npc: None,
            })
            .collect();

        let mut scene = crate::scene::SceneDefinition::new(kiran_scene.name.clone());
        scene.description = kiran_scene.description.clone();
        scene.entities = entities;
        scene.templates = templates;
        scene
    }

    /// Infer a joshua EntityKind from a kiran EntityDef's tags.
    fn infer_kind(def: &kiran::scene::EntityDef) -> crate::world::EntityKind {
        if def.tags.iter().any(|t| t == "npc") {
            crate::world::EntityKind::Npc
        } else if def.tags.iter().any(|t| t == "player") {
            crate::world::EntityKind::Player
        } else if def.tags.iter().any(|t| t == "trigger") {
            crate::world::EntityKind::Trigger
        } else if def.tags.iter().any(|t| t == "projectile") {
            crate::world::EntityKind::Projectile
        } else {
            crate::world::EntityKind::Prop
        }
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
}
