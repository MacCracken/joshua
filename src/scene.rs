//! Scene format — TOML scene definition, entity templates, prefabs.
//!
//! A scene is a declarative description of entities to spawn, their positions,
//! properties, and NPC configurations. Scenes can be loaded from TOML files or
//! constructed programmatically.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::{debug, instrument};

use crate::error::{JoshuaError, Result};
use crate::npc::{NpcConfig, NpcId, ReasoningStrategy};
use crate::world::{Entity, EntityKind, World};

// ---------------------------------------------------------------------------
// SceneEntity
// ---------------------------------------------------------------------------

/// An entity definition within a scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SceneEntity {
    /// Entity name.
    pub name: String,
    /// Entity kind.
    pub kind: EntityKind,
    /// Position in world space.
    #[serde(default)]
    pub position: [f64; 3],
    /// Rotation as euler angles (radians).
    #[serde(default)]
    pub rotation: [f64; 3],
    /// Whether the entity starts active.
    #[serde(default = "default_true")]
    pub active: bool,
    /// String tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Arbitrary key-value properties.
    #[serde(default)]
    pub properties: HashMap<String, serde_json::Value>,
    /// Optional NPC configuration (only for NPC entities).
    #[serde(default)]
    pub npc: Option<SceneNpcConfig>,
    /// Optional template name to inherit from.
    #[serde(default)]
    pub template: Option<String>,
}

fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// SceneNpcConfig
// ---------------------------------------------------------------------------

/// NPC configuration within a scene definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SceneNpcConfig {
    /// Personality prompt.
    pub personality_prompt: String,
    /// Perception radius.
    #[serde(default = "default_perception_radius")]
    pub perception_radius: f64,
    /// Memory capacity.
    #[serde(default = "default_memory_capacity")]
    pub memory_capacity: usize,
    /// Reasoning strategy.
    #[serde(default = "default_strategy")]
    pub strategy: ReasoningStrategy,
}

fn default_perception_radius() -> f64 {
    50.0
}

fn default_memory_capacity() -> usize {
    100
}

fn default_strategy() -> ReasoningStrategy {
    ReasoningStrategy::Random
}

// ---------------------------------------------------------------------------
// EntityTemplate
// ---------------------------------------------------------------------------

/// A reusable entity template (prefab) — defines defaults that scene entities can inherit.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntityTemplate {
    /// Template name (referenced by `SceneEntity::template`).
    pub name: String,
    /// Default entity kind.
    pub kind: EntityKind,
    /// Default tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Default properties.
    #[serde(default)]
    pub properties: HashMap<String, serde_json::Value>,
    /// Default NPC config (if this is an NPC template).
    #[serde(default)]
    pub npc: Option<SceneNpcConfig>,
}

// ---------------------------------------------------------------------------
// SceneDefinition
// ---------------------------------------------------------------------------

/// A complete scene definition, loadable from TOML.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SceneDefinition {
    /// Scene name.
    pub name: String,
    /// Scene description.
    #[serde(default)]
    pub description: String,
    /// RNG seed for this scene (overrides simulation config if set).
    #[serde(default)]
    pub seed: Option<u64>,
    /// Entity templates (prefabs).
    #[serde(default)]
    pub templates: Vec<EntityTemplate>,
    /// Entities to spawn.
    #[serde(default)]
    pub entities: Vec<SceneEntity>,
}

impl SceneEntity {
    /// Create a new scene entity with the given name and kind at the origin.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: EntityKind) -> Self {
        Self {
            name: name.into(),
            kind,
            position: [0.0; 3],
            rotation: [0.0; 3],
            active: true,
            tags: Vec::new(),
            properties: HashMap::new(),
            npc: None,
            template: None,
        }
    }

    /// Set the position.
    #[must_use]
    pub fn with_position(mut self, position: [f64; 3]) -> Self {
        self.position = position;
        self
    }

    /// Set a template reference.
    #[must_use]
    pub fn with_template(mut self, template: impl Into<String>) -> Self {
        self.template = Some(template.into());
        self
    }
}

impl SceneDefinition {
    /// Create a new empty scene definition.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: String::new(),
            seed: None,
            templates: Vec::new(),
            entities: Vec::new(),
        }
    }

    /// Parse a scene from a TOML string.
    pub fn from_toml(toml_str: &str) -> Result<Self> {
        toml::from_str(toml_str)
            .map_err(|e| JoshuaError::InvalidParameter(format!("invalid scene TOML: {e}")))
    }

    /// Serialize the scene to a TOML string.
    pub fn to_toml(&self) -> Result<String> {
        toml::to_string_pretty(self)
            .map_err(|e| JoshuaError::InvalidParameter(format!("scene serialization error: {e}")))
    }

    /// Find a template by name.
    #[must_use]
    pub fn find_template(&self, name: &str) -> Option<&EntityTemplate> {
        self.templates.iter().find(|t| t.name == name)
    }

    /// Spawn all entities from this scene into a world.
    ///
    /// Returns a list of `(EntityId, Option<NpcConfig>)` for each spawned entity.
    /// Entities referencing a template inherit the template's defaults.
    #[instrument(skip(self, world), fields(scene = %self.name, entity_count = self.entities.len()))]
    pub fn spawn_into(
        &self,
        world: &mut World,
    ) -> Result<Vec<(crate::world::EntityId, Option<NpcConfig>)>> {
        debug!("spawning scene into world");
        let mut results = Vec::with_capacity(self.entities.len());

        for scene_entity in &self.entities {
            // Resolve template if specified.
            let template = if let Some(ref tpl_name) = scene_entity.template {
                Some(self.find_template(tpl_name).ok_or_else(|| {
                    JoshuaError::InvalidParameter(format!("template '{tpl_name}' not found"))
                })?)
            } else {
                None
            };

            let kind = if let Some(tpl) = &template {
                tpl.kind.clone()
            } else {
                scene_entity.kind.clone()
            };

            let mut entity = Entity::new(scene_entity.name.clone(), kind);
            entity.position = scene_entity.position;
            entity.rotation = scene_entity.rotation;
            entity.active = scene_entity.active;

            // Merge tags: template tags first, then scene entity tags.
            if let Some(tpl) = &template {
                entity.tags.extend(tpl.tags.iter().cloned());
            }
            entity.tags.extend(scene_entity.tags.iter().cloned());

            // Merge properties: template first, scene entity overrides.
            if let Some(tpl) = &template {
                entity
                    .properties
                    .extend(tpl.properties.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
            entity.properties.extend(
                scene_entity
                    .properties
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone())),
            );

            let entity_id = entity.id;
            world.spawn(entity);

            // Build NPC config if present (scene entity overrides template).
            let npc_cfg_source = scene_entity
                .npc
                .as_ref()
                .or(template.and_then(|t| t.npc.as_ref()));

            let npc_config = npc_cfg_source.map(|npc| NpcConfig {
                id: NpcId::new(),
                name: scene_entity.name.clone(),
                personality_prompt: npc.personality_prompt.clone(),
                perception_radius: npc.perception_radius,
                memory_capacity: npc.memory_capacity,
            });

            results.push((entity_id, npc_config));
        }

        Ok(results)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_entity_serde_roundtrip() {
        let se = SceneEntity {
            name: "chair".into(),
            kind: EntityKind::Prop,
            position: [1.0, 2.0, 3.0],
            rotation: [0.0; 3],
            active: true,
            tags: vec!["furniture".into()],
            properties: HashMap::new(),
            npc: None,
            template: None,
        };
        let json = serde_json::to_string(&se).unwrap();
        let back: SceneEntity = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "chair");
    }

    #[test]
    fn entity_template_serde_roundtrip() {
        let tpl = EntityTemplate {
            name: "guard".into(),
            kind: EntityKind::Npc,
            tags: vec!["hostile".into()],
            properties: HashMap::new(),
            npc: Some(SceneNpcConfig {
                personality_prompt: "You are a guard.".into(),
                perception_radius: 30.0,
                memory_capacity: 50,
                strategy: ReasoningStrategy::Random,
            }),
        };
        let json = serde_json::to_string(&tpl).unwrap();
        let back: EntityTemplate = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "guard");
        assert!(back.npc.is_some());
    }

    #[test]
    fn scene_definition_from_toml() {
        let toml_str = r#"
name = "Test Scene"
description = "A test"
seed = 42

[[templates]]
name = "guard_template"
kind = "Npc"
tags = ["hostile"]

[templates.npc]
personality_prompt = "You are a guard."
perception_radius = 30.0
memory_capacity = 50

[templates.npc.strategy]
Random = []

[[entities]]
name = "chair"
kind = "Prop"
position = [1.0, 2.0, 3.0]
tags = ["furniture"]

[[entities]]
name = "guard1"
kind = "Npc"
position = [10.0, 0.0, 0.0]
template = "guard_template"
"#;

        let scene = SceneDefinition::from_toml(toml_str).unwrap();
        assert_eq!(scene.name, "Test Scene");
        assert_eq!(scene.seed, Some(42));
        assert_eq!(scene.templates.len(), 1);
        assert_eq!(scene.entities.len(), 2);
    }

    #[test]
    fn scene_definition_to_toml_roundtrip() {
        let scene = SceneDefinition {
            name: "roundtrip".into(),
            description: "test".into(),
            seed: Some(99),
            templates: vec![],
            entities: vec![SceneEntity {
                name: "item".into(),
                kind: EntityKind::Prop,
                position: [0.0; 3],
                rotation: [0.0; 3],
                active: true,
                tags: vec![],
                properties: HashMap::new(),
                npc: None,
                template: None,
            }],
        };
        let toml_str = scene.to_toml().unwrap();
        let back = SceneDefinition::from_toml(&toml_str).unwrap();
        assert_eq!(back.name, "roundtrip");
        assert_eq!(back.entities.len(), 1);
    }

    #[test]
    fn scene_spawn_into_world() {
        let scene = SceneDefinition {
            name: "test".into(),
            description: String::new(),
            seed: None,
            templates: vec![],
            entities: vec![
                SceneEntity {
                    name: "prop1".into(),
                    kind: EntityKind::Prop,
                    position: [1.0, 0.0, 0.0],
                    rotation: [0.0; 3],
                    active: true,
                    tags: vec![],
                    properties: HashMap::new(),
                    npc: None,
                    template: None,
                },
                SceneEntity {
                    name: "npc1".into(),
                    kind: EntityKind::Npc,
                    position: [5.0, 0.0, 0.0],
                    rotation: [0.0; 3],
                    active: true,
                    tags: vec![],
                    properties: HashMap::new(),
                    npc: Some(SceneNpcConfig {
                        personality_prompt: "Hello".into(),
                        perception_radius: 50.0,
                        memory_capacity: 100,
                        strategy: ReasoningStrategy::Random,
                    }),
                    template: None,
                },
            ],
        };

        let mut world = World::new();
        let results = scene.spawn_into(&mut world).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(world.entity_count(), 2);

        // First entity is a prop, no NPC config.
        assert!(results[0].1.is_none());
        // Second is an NPC.
        assert!(results[1].1.is_some());
        assert_eq!(results[1].1.as_ref().unwrap().name, "npc1");
    }

    #[test]
    fn scene_spawn_with_template() {
        let scene = SceneDefinition {
            name: "template_test".into(),
            description: String::new(),
            seed: None,
            templates: vec![EntityTemplate {
                name: "guard".into(),
                kind: EntityKind::Npc,
                tags: vec!["hostile".into()],
                properties: HashMap::new(),
                npc: Some(SceneNpcConfig {
                    personality_prompt: "Guard duty.".into(),
                    perception_radius: 30.0,
                    memory_capacity: 50,
                    strategy: ReasoningStrategy::Random,
                }),
            }],
            entities: vec![SceneEntity {
                name: "guard1".into(),
                kind: EntityKind::Npc, // will be overridden by template
                position: [10.0, 0.0, 0.0],
                rotation: [0.0; 3],
                active: true,
                tags: vec!["patrol".into()],
                properties: HashMap::new(),
                npc: None, // inherits from template
                template: Some("guard".into()),
            }],
        };

        let mut world = World::new();
        let results = scene.spawn_into(&mut world).unwrap();
        assert_eq!(results.len(), 1);

        let (eid, npc_cfg) = &results[0];
        let entity = world.get(*eid).unwrap();

        // Should have both template and entity tags.
        assert!(entity.has_tag("hostile"));
        assert!(entity.has_tag("patrol"));

        // NPC config inherited from template.
        let npc = npc_cfg.as_ref().unwrap();
        assert_eq!(npc.personality_prompt, "Guard duty.");
    }

    #[test]
    fn scene_spawn_missing_template_errors() {
        let scene = SceneDefinition {
            name: "bad".into(),
            description: String::new(),
            seed: None,
            templates: vec![],
            entities: vec![SceneEntity {
                name: "orphan".into(),
                kind: EntityKind::Prop,
                position: [0.0; 3],
                rotation: [0.0; 3],
                active: true,
                tags: vec![],
                properties: HashMap::new(),
                npc: None,
                template: Some("nonexistent".into()),
            }],
        };

        let mut world = World::new();
        assert!(scene.spawn_into(&mut world).is_err());
    }

    #[test]
    fn scene_invalid_toml_errors() {
        let bad = "this is not valid TOML {{{";
        assert!(SceneDefinition::from_toml(bad).is_err());
    }

    #[test]
    fn scene_definition_serde_roundtrip() {
        let scene = SceneDefinition {
            name: "test".into(),
            description: "a scene".into(),
            seed: Some(1),
            templates: vec![],
            entities: vec![],
        };
        let json = serde_json::to_string(&scene).unwrap();
        let back: SceneDefinition = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "test");
    }

    #[test]
    fn scene_npc_config_serde_roundtrip() {
        let cfg = SceneNpcConfig {
            personality_prompt: "test".into(),
            perception_radius: 10.0,
            memory_capacity: 50,
            strategy: ReasoningStrategy::Random,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let _back: SceneNpcConfig = serde_json::from_str(&json).unwrap();
    }
}
