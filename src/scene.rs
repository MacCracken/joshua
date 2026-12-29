//! Scene format — TOML scene definition, entity templates, prefabs.
//!
//! A scene is a declarative description of entities to spawn, their positions,
//! properties, and NPC configurations. Scenes can be loaded from TOML files or
//! constructed programmatically.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use tracing::{debug, instrument};

use crate::error::{JoshuaError, Result};
use crate::npc::{Npc, NpcConfig, ReasoningStrategy};
use crate::world::{Entity, EntityId, EntityKind, World};

// ---------------------------------------------------------------------------
// SceneEntity
// ---------------------------------------------------------------------------

/// An entity definition within a scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SceneEntity {
    /// Entity name.
    pub name: String,
    /// Entity kind. If the entity has a template, that decides the kind instead.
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
    #[serde(default, serialize_with = "crate::serde_util::sorted_map")]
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
    /// How fast the NPC walks, in world units per second.
    #[serde(default = "crate::npc::default_speed")]
    pub speed: f64,
    /// Reasoning strategy.
    #[serde(default = "default_strategy")]
    pub strategy: ReasoningStrategy,
}

impl SceneNpcConfig {
    /// Create a config with the given personality prompt and the same defaults as in a
    /// scene file.
    #[must_use]
    pub fn new(personality_prompt: impl Into<String>) -> Self {
        Self {
            personality_prompt: personality_prompt.into(),
            perception_radius: default_perception_radius(),
            memory_capacity: default_memory_capacity(),
            speed: crate::npc::default_speed(),
            strategy: default_strategy(),
        }
    }

    /// Set the reasoning strategy.
    #[must_use]
    pub fn with_strategy(mut self, strategy: ReasoningStrategy) -> Self {
        self.strategy = strategy;
        self
    }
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
    #[serde(default, serialize_with = "crate::serde_util::sorted_map")]
    pub properties: HashMap<String, serde_json::Value>,
    /// Default NPC config (if this is an NPC template).
    #[serde(default)]
    pub npc: Option<SceneNpcConfig>,
}

impl EntityTemplate {
    /// Create a template with the given name and kind, and nothing else.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: EntityKind) -> Self {
        Self {
            name: name.into(),
            kind,
            tags: Vec::new(),
            properties: HashMap::new(),
            npc: None,
        }
    }

    /// Set the default NPC config.
    #[must_use]
    pub fn with_npc(mut self, npc: SceneNpcConfig) -> Self {
        self.npc = Some(npc);
        self
    }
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
    /// RNG seed for this scene. Overrides the simulation config in
    /// [`Simulation::load_scene`](crate::simulation::Simulation::load_scene).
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

    /// Set the NPC config.
    #[must_use]
    pub fn with_npc(mut self, npc: SceneNpcConfig) -> Self {
        self.npc = Some(npc);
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

    /// Check for mistakes that would make the scene spawn wrong or not at all.
    ///
    /// Returns an error if two templates have the same name, an entity refers to a template
    /// that does not exist, a position or rotation is not finite, or the perception radius or
    /// speed of an NPC is negative or NaN.
    pub fn validate(&self) -> Result<()> {
        let error = |message: String| {
            Err(JoshuaError::InvalidParameter(format!(
                "scene '{}': {message}",
                self.name
            )))
        };
        let check_npc = |owner: &str, name: &str, npc: &Option<SceneNpcConfig>| {
            let Some(npc) = npc else {
                return Ok(());
            };
            if npc.perception_radius.is_nan() || npc.perception_radius < 0.0 {
                return error(format!("{owner} '{name}' has a bad perception radius"));
            }
            if !npc.speed.is_finite() || npc.speed < 0.0 {
                return error(format!("{owner} '{name}' has a bad speed"));
            }
            Ok(())
        };

        let mut templates = HashSet::new();
        for template in &self.templates {
            if !templates.insert(template.name.as_str()) {
                return error(format!("there are two templates '{}'", template.name));
            }
            check_npc("template", &template.name, &template.npc)?;
        }
        for entity in &self.entities {
            if let Some(name) = &entity.template
                && !templates.contains(name.as_str())
            {
                return error(format!(
                    "template '{name}' of entity '{}' not found",
                    entity.name
                ));
            }
            let mut numbers = entity.position.iter().chain(&entity.rotation);
            if !numbers.all(|v| v.is_finite()) {
                return error(format!(
                    "position or rotation of entity '{}' is not finite",
                    entity.name
                ));
            }
            check_npc("entity", &entity.name, &entity.npc)?;
        }
        Ok(())
    }

    /// Apply the template of an entity, and split off its NPC configuration.
    pub(crate) fn resolve(
        &self,
        definition: &SceneEntity,
    ) -> Result<(Entity, Option<(NpcConfig, ReasoningStrategy)>)> {
        let template = match &definition.template {
            Some(name) => Some(self.find_template(name).ok_or_else(|| {
                JoshuaError::InvalidParameter(format!("template '{name}' not found"))
            })?),
            None => None,
        };

        let kind = template.map_or(&definition.kind, |t| &t.kind);
        let mut entity = Entity::new(definition.name.clone(), kind.clone());
        entity.position = definition.position;
        entity.rotation = definition.rotation;
        entity.active = definition.active;

        // Template first: the entity's own tags come last, and its properties win.
        if let Some(template) = template {
            entity.tags.clone_from(&template.tags);
            entity.properties.clone_from(&template.properties);
        }
        entity.tags.extend(definition.tags.iter().cloned());
        entity.properties.extend(
            definition
                .properties
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );

        let npc = definition
            .npc
            .as_ref()
            .or_else(|| template?.npc.as_ref())
            .map(|npc| {
                let config = NpcConfig::new(definition.name.clone())
                    .with_personality(npc.personality_prompt.clone())
                    .with_perception_radius(npc.perception_radius)
                    .with_memory_capacity(npc.memory_capacity)
                    .with_speed(npc.speed);
                (config, npc.strategy.clone())
            });
        Ok((entity, npc))
    }

    /// Spawn all entities from this scene into a world.
    ///
    /// Returns a list of `(EntityId, Option<NpcConfig>)` for each spawned entity.
    /// Entities referencing a template inherit the template's defaults. The reasoning
    /// strategies are not part of the result: use [`spawn_npcs`](Self::spawn_npcs) or
    /// [`Simulation::load_scene`](crate::simulation::Simulation::load_scene) for scenes
    /// with NPCs.
    ///
    /// Returns an error, and spawns nothing, if the scene is not [valid](Self::validate).
    #[instrument(skip(self, world), fields(scene = %self.name, entity_count = self.entities.len()))]
    pub fn spawn_into(&self, world: &mut World) -> Result<Vec<(EntityId, Option<NpcConfig>)>> {
        let mut spawned = Vec::with_capacity(self.entities.len());
        self.spawn_each(world, |id, npc| {
            spawned.push((id, npc.map(|(config, _)| config)));
        })?;
        Ok(spawned)
    }

    /// Spawn all entities from this scene into a world, and create the NPCs.
    ///
    /// Returns an [`Npc`] with the scene's reasoning strategy for each entity with an NPC
    /// configuration, in the order of the scene.
    ///
    /// Returns an error, and spawns nothing, if the scene is not [valid](Self::validate).
    pub fn spawn_npcs(&self, world: &mut World) -> Result<Vec<Npc>> {
        let mut npcs = Vec::new();
        self.spawn_each(world, |id, npc| {
            if let Some((config, strategy)) = npc {
                npcs.push(Npc::new(config, id, strategy));
            }
        })?;
        Ok(npcs)
    }

    fn spawn_each(
        &self,
        world: &mut World,
        mut spawned: impl FnMut(EntityId, Option<(NpcConfig, ReasoningStrategy)>),
    ) -> Result<()> {
        self.validate()?;
        debug!(scene = %self.name, "spawning scene into world");
        world.reserve(self.entities.len());
        for definition in &self.entities {
            let (entity, npc) = self.resolve(definition)?;
            spawned(world.spawn(entity), npc);
        }
        Ok(())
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
                speed: 3.0,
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
                        speed: 3.0,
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
                    speed: 3.0,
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
            speed: 3.0,
            strategy: ReasoningStrategy::Random,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let _back: SceneNpcConfig = serde_json::from_str(&json).unwrap();
    }

    #[test]
    fn spawn_npcs_keeps_the_strategy() {
        let script = ReasoningStrategy::Scripted {
            actions: vec![crate::npc::NpcAction::Think],
        };
        let mut scene = SceneDefinition::new("s");
        scene.templates.push(
            EntityTemplate::new("guard", EntityKind::Npc)
                .with_npc(SceneNpcConfig::new("Guard.").with_strategy(script)),
        );
        scene.entities = vec![
            SceneEntity::new("chair", EntityKind::Prop),
            SceneEntity::new("from_template", EntityKind::Npc).with_template("guard"),
            SceneEntity::new("own", EntityKind::Npc)
                .with_template("guard")
                .with_npc(SceneNpcConfig::new("Own.")),
        ];
        let mut world = World::new();
        let npcs = scene.spawn_npcs(&mut world).unwrap();
        assert_eq!(world.entity_count(), 3);
        assert_eq!(npcs.len(), 2);
        assert!(matches!(
            npcs[0].strategy,
            ReasoningStrategy::Scripted { .. }
        ));
        assert!(matches!(npcs[1].strategy, ReasoningStrategy::Random));
        assert_eq!(world.get(npcs[1].entity_id).unwrap().name, "own");
        assert_eq!(npcs[1].config.personality_prompt, "Own.");
    }

    #[test]
    fn validate_finds_mistakes() {
        let valid = SceneDefinition::new("s");
        assert!(valid.validate().is_ok());

        let mut scene = valid.clone();
        scene.templates = vec![
            EntityTemplate::new("t", EntityKind::Prop),
            EntityTemplate::new("t", EntityKind::Npc),
        ];
        let message = scene.validate().unwrap_err().to_string();
        assert!(message.contains("two templates 't'"), "{message}");

        for radius in [-1.0, f64::NAN] {
            let mut npc = SceneNpcConfig::new("");
            npc.perception_radius = radius;
            let mut scene = valid.clone();
            scene.entities = vec![SceneEntity::new("e", EntityKind::Npc).with_npc(npc.clone())];
            assert!(scene.validate().is_err());
            let mut scene = valid.clone();
            scene.templates = vec![EntityTemplate::new("t", EntityKind::Npc).with_npc(npc)];
            assert!(scene.validate().is_err());
        }
    }

    #[test]
    fn properties_of_the_entity_win() {
        let mut template = EntityTemplate::new("t", EntityKind::Prop);
        template.properties.insert("a".into(), 1.into());
        template.properties.insert("b".into(), 1.into());
        let mut entity = SceneEntity::new("e", EntityKind::Prop).with_template("t");
        entity.properties.insert("b".into(), 2.into());
        let mut scene = SceneDefinition::new("s");
        scene.templates.push(template);
        scene.entities.push(entity);
        let mut world = World::new();
        let id = scene.spawn_into(&mut world).unwrap()[0].0;
        let properties = &world.get(id).unwrap().properties;
        assert_eq!((&properties["a"], &properties["b"]), (&1.into(), &2.into()));
    }
}
