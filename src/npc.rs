//! NPC (Non-Player Character) system — identity, configuration, perception, memory,
//! reasoning, and actions.
//!
//! When the `npc` feature is enabled, NPCs gain emotional state (via bhava's
//! `EmotionalState`), relationship tracking (`RelationshipGraph`), mood triggers,
//! and mood contagion between nearby NPCs.

use std::collections::VecDeque;
use std::fmt;

use tracing::{debug, trace};

use hisab::DVec3;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{JoshuaError, Result};
use crate::world::{EntityId, EntityKind, World};

// ---------------------------------------------------------------------------
// NpcId
// ---------------------------------------------------------------------------

/// Unique identifier for an NPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NpcId(pub Uuid);

impl NpcId {
    /// Generate a new random NPC ID.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for NpcId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for NpcId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ---------------------------------------------------------------------------
// NpcConfig
// ---------------------------------------------------------------------------

/// Configuration for spawning an NPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NpcConfig {
    /// Unique NPC identifier.
    pub id: NpcId,
    /// Display name.
    pub name: String,
    /// System prompt describing the NPC's personality and role.
    pub personality_prompt: String,
    /// How far the NPC can perceive entities (world units).
    pub perception_radius: f64,
    /// Maximum number of memory entries the NPC retains.
    pub memory_capacity: usize,
}

impl NpcConfig {
    /// Create a new NPC config with the given name and sensible defaults.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: NpcId::new(),
            name: name.into(),
            personality_prompt: String::new(),
            perception_radius: 50.0,
            memory_capacity: 100,
        }
    }

    /// Set the personality prompt.
    #[must_use]
    pub fn with_personality(mut self, prompt: impl Into<String>) -> Self {
        self.personality_prompt = prompt.into();
        self
    }

    /// Set the perception radius.
    #[must_use]
    pub fn with_perception_radius(mut self, radius: f64) -> Self {
        self.perception_radius = radius;
        self
    }

    /// Set the memory capacity.
    #[must_use]
    pub fn with_memory_capacity(mut self, capacity: usize) -> Self {
        self.memory_capacity = capacity;
        self
    }
}

// ---------------------------------------------------------------------------
// NpcAction
// ---------------------------------------------------------------------------

/// Actions an NPC can take in a simulation tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NpcAction {
    /// Move to a position.
    Move {
        /// X coordinate.
        x: f64,
        /// Y coordinate.
        y: f64,
        /// Z coordinate.
        z: f64,
    },
    /// Say something.
    Speak {
        /// The message content.
        message: String,
    },
    /// Interact with another entity.
    Interact {
        /// Target entity identifier.
        target: String,
    },
    /// Do nothing this tick.
    Wait,
    /// Internal reasoning step (no visible action).
    Think,
}

impl NpcAction {
    /// Create a Move action from a `DVec3`.
    #[must_use]
    pub fn move_to(pos: DVec3) -> Self {
        Self::Move {
            x: pos.x,
            y: pos.y,
            z: pos.z,
        }
    }
}

// ---------------------------------------------------------------------------
// Perception
// ---------------------------------------------------------------------------

/// A snapshot of what an NPC can perceive on a given tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Perception {
    /// Tick when the perception was taken.
    pub tick: u64,
    /// Entities within the NPC's perception radius.
    pub visible_entities: Vec<PerceivedEntity>,
}

/// A perceived entity — position and metadata visible to the NPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PerceivedEntity {
    /// Entity identifier.
    pub entity_id: EntityId,
    /// Entity name.
    pub name: String,
    /// Entity kind.
    pub kind: EntityKind,
    /// Distance from the NPC.
    pub distance: f64,
    /// Entity position.
    pub position: [f64; 3],
}

// ---------------------------------------------------------------------------
// MemoryEntry
// ---------------------------------------------------------------------------

/// A single memory entry in an NPC's memory buffer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MemoryEntry {
    /// The NPC perceived something.
    Perceived {
        /// Tick when this was perceived.
        tick: u64,
        /// Description of what was perceived.
        description: String,
    },
    /// The NPC performed an action.
    Acted {
        /// Tick when the action was taken.
        tick: u64,
        /// The action performed.
        action: NpcAction,
    },
    /// The NPC received a message or signal.
    Received {
        /// Tick when the message was received.
        tick: u64,
        /// Source of the message.
        source: String,
        /// Content of the message.
        content: String,
    },
    /// The NPC's mood changed.
    MoodChanged {
        /// Tick when the mood changed.
        tick: u64,
        /// Description of the mood change.
        description: String,
    },
    /// A custom memory entry.
    Custom {
        /// Tick when the memory was created.
        tick: u64,
        /// Kind tag.
        kind: String,
        /// Payload.
        payload: serde_json::Value,
    },
}

impl MemoryEntry {
    /// The tick when this memory was created.
    #[must_use]
    pub fn tick(&self) -> u64 {
        match self {
            Self::Perceived { tick, .. }
            | Self::Acted { tick, .. }
            | Self::Received { tick, .. }
            | Self::MoodChanged { tick, .. }
            | Self::Custom { tick, .. } => *tick,
        }
    }
}

// ---------------------------------------------------------------------------
// NpcMemory
// ---------------------------------------------------------------------------

/// Ring-buffer memory for an NPC — oldest entries are evicted when capacity is reached.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NpcMemory {
    capacity: usize,
    entries: VecDeque<MemoryEntry>,
}

impl NpcMemory {
    /// Create a new NPC memory with the given capacity.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: VecDeque::with_capacity(capacity.min(1024)),
        }
    }

    /// Push a new memory entry, evicting the oldest if at capacity.
    pub fn push(&mut self, entry: MemoryEntry) {
        if self.entries.len() >= self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    /// Number of entries currently stored.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the memory is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The maximum number of entries.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Iterate over all entries (oldest first).
    #[must_use = "iterator must be consumed to access memory entries"]
    pub fn iter(&self) -> impl Iterator<Item = &MemoryEntry> {
        self.entries.iter()
    }

    /// Get the N most recent entries.
    #[must_use]
    pub fn recent(&self, n: usize) -> Vec<&MemoryEntry> {
        self.entries.iter().rev().take(n).collect()
    }

    /// Clear all entries.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

// ---------------------------------------------------------------------------
// ReasoningStrategy
// ---------------------------------------------------------------------------

/// Strategy for how an NPC selects its next action.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ReasoningStrategy {
    /// Pick a random valid action (useful for testing / placeholder NPCs).
    Random,
    /// Follow a fixed script of actions in order, looping.
    Scripted {
        /// The ordered list of actions to cycle through.
        actions: Vec<NpcAction>,
    },
    /// Rule-based: first matching rule wins.
    RuleBased {
        /// Ordered list of rules.
        rules: Vec<NpcRule>,
    },
    /// AI-driven reasoning (requires the `npc` feature for agnosai/bhava integration).
    AiDriven {
        /// Model identifier or provider hint.
        model: String,
    },
}

/// A single rule in a rule-based NPC reasoning strategy.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NpcRule {
    /// Human-readable description of when this rule fires.
    pub condition: String,
    /// The action to take when the condition is met.
    pub action: NpcAction,
    /// Priority (higher = checked first). Default 0.
    pub priority: i32,
}

// ---------------------------------------------------------------------------
// Npc
// ---------------------------------------------------------------------------

/// A live NPC instance in the simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Npc {
    /// Configuration.
    pub config: NpcConfig,
    /// The entity this NPC controls.
    pub entity_id: EntityId,
    /// Memory buffer.
    pub memory: NpcMemory,
    /// How this NPC picks actions.
    pub strategy: ReasoningStrategy,
    /// The last action this NPC took (if any).
    pub last_action: Option<NpcAction>,
    /// Number of ticks this NPC has been alive.
    pub ticks_alive: u64,
    /// Emotional state powered by bhava (requires `npc` feature).
    #[cfg(feature = "npc")]
    pub emotional_state: bhava::mood::EmotionalState,
    /// Relationship graph to other entities (requires `npc` feature).
    #[cfg(feature = "npc")]
    pub relationships: bhava::relationship::RelationshipGraph,
}

impl Npc {
    /// Create a new NPC tied to an entity.
    #[must_use]
    pub fn new(config: NpcConfig, entity_id: EntityId, strategy: ReasoningStrategy) -> Self {
        let memory = NpcMemory::new(config.memory_capacity);
        Self {
            config,
            entity_id,
            memory,
            strategy,
            last_action: None,
            ticks_alive: 0,
            #[cfg(feature = "npc")]
            emotional_state: bhava::mood::EmotionalState::new(),
            #[cfg(feature = "npc")]
            relationships: bhava::relationship::RelationshipGraph::new(),
        }
    }

    /// Gather perception from the world for this NPC.
    pub fn perceive(&self, world: &World, tick: u64) -> Result<Perception> {
        let entity = world.get(self.entity_id).ok_or_else(|| {
            JoshuaError::NpcError(format!("NPC entity {} not found in world", self.entity_id))
        })?;
        let center = entity.position_vec();
        let nearby = world.query_radius(center, self.config.perception_radius);

        let visible_entities = nearby
            .into_iter()
            .filter(|e| e.id != self.entity_id)
            .map(|e| PerceivedEntity {
                entity_id: e.id,
                name: e.name.clone(),
                kind: e.kind.clone(),
                distance: center.distance(e.position_vec()),
                position: e.position,
            })
            .collect();

        Ok(Perception {
            tick,
            visible_entities,
        })
    }

    /// Select the next action based on the NPC's reasoning strategy.
    ///
    /// For `Scripted` strategy, cycles through the action list based on `ticks_alive`.
    /// For `RuleBased`, returns the highest-priority rule's action.
    /// For `Random` and `AiDriven`, returns `Wait` as a default (callers should
    /// provide their own logic for these strategies).
    #[must_use]
    pub fn select_action(&self) -> NpcAction {
        match &self.strategy {
            ReasoningStrategy::Scripted { actions } if !actions.is_empty() => {
                let idx = (self.ticks_alive as usize) % actions.len();
                actions[idx].clone()
            }
            ReasoningStrategy::RuleBased { rules } if !rules.is_empty() => rules
                .iter()
                .max_by_key(|r| r.priority)
                .map(|r| r.action.clone())
                .unwrap_or(NpcAction::Wait),
            _ => NpcAction::Wait,
        }
    }

    /// Advance the NPC by one tick: perceive, record memory, select action.
    ///
    /// When the `npc` feature is enabled, also applies mood decay and generates
    /// mood events from perception.
    pub fn tick(&mut self, world: &World, tick: u64) -> Result<NpcAction> {
        self.ticks_alive += 1;
        trace!(npc = %self.config.name, tick, ticks_alive = self.ticks_alive, "npc tick");

        let perception = self.perceive(world, tick)?;

        // Record perception memories.
        if !perception.visible_entities.is_empty() {
            let desc = perception
                .visible_entities
                .iter()
                .map(|e| format!("{}({:.1}m)", e.name, e.distance))
                .collect::<Vec<_>>()
                .join(", ");
            self.memory.push(MemoryEntry::Perceived {
                tick,
                description: format!("Saw: {desc}"),
            });
        }

        // Apply emotional processing when bhava is available.
        #[cfg(feature = "npc")]
        self.process_emotions(tick, &perception);

        let action = self.select_action();
        debug!(npc = %self.config.name, tick, action = ?action, "npc action selected");
        self.memory.push(MemoryEntry::Acted {
            tick,
            action: action.clone(),
        });
        self.last_action = Some(action.clone());

        Ok(action)
    }
}

// ===========================================================================
// Bhava integration (behind `npc` feature)
// ===========================================================================

#[cfg(feature = "npc")]
impl Npc {
    /// Create an NPC with a custom emotional baseline.
    #[must_use]
    pub fn with_emotional_baseline(mut self, baseline: bhava::mood::MoodVector) -> Self {
        self.emotional_state = bhava::mood::EmotionalState::with_baseline(baseline);
        self
    }

    /// Create an NPC with a custom decay half-life for emotions.
    pub fn with_decay_half_life(mut self, secs: f64) -> Result<Self> {
        self.emotional_state
            .set_decay_half_life(secs)
            .map_err(|e| JoshuaError::NpcError(format!("invalid decay half-life: {e}")))?;
        Ok(self)
    }

    /// Apply a mood trigger to this NPC.
    pub fn apply_mood_trigger(&mut self, trigger: &bhava::mood::MoodTrigger, tick: u64) {
        self.emotional_state.apply_trigger(trigger);
        let state = self.emotional_state.classify();
        self.memory.push(MemoryEntry::MoodChanged {
            tick,
            description: format!("Mood: {} (trigger: {})", state, trigger.name),
        });
        trace!(
            npc = %self.config.name,
            trigger = %trigger.name,
            mood = %state,
            "mood trigger applied"
        );
    }

    /// Stimulate a single emotion dimension.
    pub fn stimulate(&mut self, emotion: bhava::mood::Emotion, intensity: f32, tick: u64) {
        self.emotional_state.stimulate(emotion, intensity);
        let state = self.emotional_state.classify();
        self.memory.push(MemoryEntry::MoodChanged {
            tick,
            description: format!(
                "Mood: {} ({} {}{:.2})",
                state,
                emotion,
                if intensity >= 0.0 { "+" } else { "" },
                intensity
            ),
        });
    }

    /// Get the current classified mood state.
    #[must_use]
    pub fn mood_state(&self) -> bhava::mood::MoodState {
        self.emotional_state.classify()
    }

    /// Get the current mood vector.
    #[must_use]
    pub fn mood(&self) -> &bhava::mood::MoodVector {
        &self.emotional_state.mood
    }

    /// Record an interaction with another entity, updating the relationship.
    pub fn record_interaction(&mut self, target: &str, affinity_delta: f32, trust_delta: f32) {
        self.relationships.record_interaction(
            &self.config.name,
            target,
            affinity_delta,
            trust_delta,
        );
    }

    /// Get the relationship to another entity (if any).
    #[must_use]
    pub fn relationship_to(&self, target: &str) -> Option<&bhava::relationship::Relationship> {
        self.relationships.get(&self.config.name, target)
    }

    /// Get all allies of this NPC.
    #[must_use]
    pub fn allies(&self) -> Vec<&bhava::relationship::Relationship> {
        self.relationships.allies(&self.config.name)
    }

    /// Get all rivals of this NPC.
    #[must_use]
    pub fn rivals(&self) -> Vec<&bhava::relationship::Relationship> {
        self.relationships.rivals(&self.config.name)
    }

    /// Internal: process emotions from perception events.
    fn process_emotions(&mut self, tick: u64, perception: &Perception) {
        // Apply mood decay using a deterministic timestamp derived from tick number.
        // Using wall-clock time would break deterministic replay.
        let deterministic_now =
            chrono::DateTime::from_timestamp(tick as i64, 0).unwrap_or_else(chrono::Utc::now);
        self.emotional_state.apply_decay(deterministic_now);

        // Generate emotional responses to perception.
        for entity in &perception.visible_entities {
            match entity.kind {
                // Seeing hostile entities triggers threat response.
                EntityKind::Projectile => {
                    let trigger = bhava::mood::trigger_threatened();
                    // Scale intensity by proximity (closer = more intense).
                    let proximity_factor =
                        (1.0 - (entity.distance / self.config.perception_radius) as f32).max(0.0);
                    for &(emotion, base_intensity) in &trigger.responses {
                        self.emotional_state
                            .stimulate(emotion, base_intensity * proximity_factor);
                    }
                    self.memory.push(MemoryEntry::MoodChanged {
                        tick,
                        description: format!(
                            "Threatened by {} at {:.1}m",
                            entity.name, entity.distance
                        ),
                    });
                }
                // Seeing other NPCs can affect social emotions.
                EntityKind::Npc => {
                    // Check if we have a relationship with this entity.
                    if let Some(rel) = self.relationships.get(&self.config.name, &entity.name) {
                        if rel.is_positive() {
                            self.emotional_state
                                .stimulate(bhava::mood::Emotion::Joy, 0.05);
                            self.emotional_state
                                .stimulate(bhava::mood::Emotion::Trust, 0.05);
                        } else if rel.is_negative() {
                            self.emotional_state
                                .stimulate(bhava::mood::Emotion::Arousal, 0.1);
                            self.emotional_state
                                .stimulate(bhava::mood::Emotion::Trust, -0.1);
                        }
                    } else {
                        // Unknown NPC — mild curiosity.
                        self.emotional_state
                            .stimulate(bhava::mood::Emotion::Interest, 0.02);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Apply mood contagion between NPCs that are within perception range of each other.
///
/// Requires the `npc` feature. Uses bhava's contagion model to spread emotions
/// between nearby NPCs, modulated by their relationship affinity.
#[cfg(feature = "npc")]
pub fn apply_mood_contagion(npcs: &mut [Npc], world: &World) {
    use bhava::mood::{ContagionParams, compute_contagion};

    let npc_count = npcs.len();
    if npc_count < 2 {
        return;
    }

    // Collect positions and moods (avoid borrow conflicts).
    let snapshots: Vec<(EntityId, [f64; 3], bhava::mood::MoodVector, f64)> = npcs
        .iter()
        .filter_map(|npc| {
            world.get(npc.entity_id).map(|e| {
                (
                    npc.entity_id,
                    e.position,
                    npc.emotional_state.mood.clone(),
                    npc.config.perception_radius,
                )
            })
        })
        .collect();

    // Compute contagion deltas.
    let default_params = ContagionParams::default();
    let mut deltas: Vec<bhava::mood::MoodVector> =
        vec![bhava::mood::MoodVector::neutral(); npc_count];

    for (i, (_, pos_i, _, radius_i)) in snapshots.iter().enumerate() {
        for (j, (_, pos_j, mood_j, _)) in snapshots.iter().enumerate() {
            if i == j {
                continue;
            }
            let dist = DVec3::new(pos_i[0], pos_i[1], pos_i[2])
                .distance(DVec3::new(pos_j[0], pos_j[1], pos_j[2]));
            if dist > *radius_i {
                continue;
            }

            // Look up affinity between the two NPCs.
            let affinity = npcs[i]
                .relationships
                .get(&npcs[i].config.name, &npcs[j].config.name)
                .map(|r| r.affinity)
                .unwrap_or(0.0);

            let delta = compute_contagion(mood_j, &default_params, &default_params, affinity);
            for &e in bhava::mood::Emotion::ALL {
                deltas[i].nudge(e, delta.get(e));
            }
        }
    }

    // Apply deltas.
    for (i, npc) in npcs.iter_mut().enumerate() {
        let intensity = deltas[i].intensity();
        if intensity > 0.01 {
            for &e in bhava::mood::Emotion::ALL {
                npc.emotional_state.stimulate(e, deltas[i].get(e));
            }
            trace!(npc = %npc.config.name, intensity, "mood contagion applied");
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Entity;

    fn make_npc_config() -> NpcConfig {
        NpcConfig {
            id: NpcId::new(),
            name: "WOPR".into(),
            personality_prompt: "You are a military computer.".into(),
            perception_radius: 50.0,
            memory_capacity: 100,
        }
    }

    #[test]
    fn npc_id_display() {
        let id = NpcId::new();
        let s = id.to_string();
        assert!(!s.is_empty());
    }

    #[test]
    fn npc_id_serde_roundtrip() {
        let id = NpcId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: NpcId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }

    #[test]
    fn npc_config_serde_roundtrip() {
        let cfg = make_npc_config();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: NpcConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "WOPR");
        assert_eq!(back.memory_capacity, 100);
    }

    #[test]
    fn npc_action_serde_roundtrip() {
        let action = NpcAction::Speak {
            message: "Shall we play a game?".into(),
        };
        let json = serde_json::to_string(&action).unwrap();
        let back: NpcAction = serde_json::from_str(&json).unwrap();
        assert!(matches!(back, NpcAction::Speak { message } if message == "Shall we play a game?"));
    }

    #[test]
    fn npc_action_move_to() {
        let action = NpcAction::move_to(DVec3::new(1.0, 2.0, 3.0));
        assert!(
            matches!(action, NpcAction::Move { x, y, z } if (x - 1.0).abs() < f64::EPSILON && (y - 2.0).abs() < f64::EPSILON && (z - 3.0).abs() < f64::EPSILON)
        );
    }

    #[test]
    fn memory_push_and_evict() {
        let mut mem = NpcMemory::new(3);
        assert!(mem.is_empty());

        for i in 0..5 {
            mem.push(MemoryEntry::Perceived {
                tick: i,
                description: format!("tick {i}"),
            });
        }
        assert_eq!(mem.len(), 3);
        let ticks: Vec<u64> = mem.iter().map(|e| e.tick()).collect();
        assert_eq!(ticks, vec![2, 3, 4]);
    }

    #[test]
    fn memory_recent() {
        let mut mem = NpcMemory::new(10);
        for i in 0..5 {
            mem.push(MemoryEntry::Perceived {
                tick: i,
                description: format!("tick {i}"),
            });
        }
        let recent = mem.recent(2);
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].tick(), 4);
        assert_eq!(recent[1].tick(), 3);
    }

    #[test]
    fn memory_serde_roundtrip() {
        let mut mem = NpcMemory::new(10);
        mem.push(MemoryEntry::Perceived {
            tick: 1,
            description: "saw something".into(),
        });
        mem.push(MemoryEntry::Acted {
            tick: 2,
            action: NpcAction::Wait,
        });
        mem.push(MemoryEntry::MoodChanged {
            tick: 3,
            description: "felt happy".into(),
        });
        let json = serde_json::to_string(&mem).unwrap();
        let back: NpcMemory = serde_json::from_str(&json).unwrap();
        assert_eq!(back.len(), 3);
    }

    #[test]
    fn perception_serde_roundtrip() {
        let p = Perception {
            tick: 5,
            visible_entities: vec![PerceivedEntity {
                entity_id: EntityId::new(),
                name: "target".into(),
                kind: EntityKind::Prop,
                distance: 10.5,
                position: [1.0, 2.0, 3.0],
            }],
        };
        let json = serde_json::to_string(&p).unwrap();
        let back: Perception = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick, 5);
        assert_eq!(back.visible_entities.len(), 1);
    }

    #[test]
    fn npc_perceive_in_world() {
        let mut world = World::new();

        let mut npc_entity = Entity::new("guard", EntityKind::Npc);
        npc_entity.position = [0.0, 0.0, 0.0];
        let npc_eid = npc_entity.id;
        world.spawn(npc_entity);

        let mut nearby = Entity::new("chair", EntityKind::Prop);
        nearby.position = [5.0, 0.0, 0.0];
        world.spawn(nearby);

        let mut far = Entity::new("distant", EntityKind::Prop);
        far.position = [200.0, 0.0, 0.0];
        world.spawn(far);

        let cfg = NpcConfig {
            id: NpcId::new(),
            name: "guard".into(),
            personality_prompt: String::new(),
            perception_radius: 50.0,
            memory_capacity: 10,
        };
        let npc = Npc::new(cfg, npc_eid, ReasoningStrategy::Random);
        let perception = npc.perceive(&world, 1).unwrap();

        assert_eq!(perception.visible_entities.len(), 1);
        assert_eq!(perception.visible_entities[0].name, "chair");
    }

    #[test]
    fn npc_perceive_excludes_self() {
        let mut world = World::new();
        let mut npc_entity = Entity::new("npc", EntityKind::Npc);
        npc_entity.position = [0.0; 3];
        let npc_eid = npc_entity.id;
        world.spawn(npc_entity);

        let cfg = NpcConfig {
            id: NpcId::new(),
            name: "npc".into(),
            personality_prompt: String::new(),
            perception_radius: 100.0,
            memory_capacity: 10,
        };
        let npc = Npc::new(cfg, npc_eid, ReasoningStrategy::Random);
        let perception = npc.perceive(&world, 1).unwrap();
        assert!(perception.visible_entities.is_empty());
    }

    #[test]
    fn npc_scripted_strategy() {
        let cfg = make_npc_config();
        let entity_id = EntityId::new();
        let strategy = ReasoningStrategy::Scripted {
            actions: vec![NpcAction::Wait, NpcAction::Think],
        };
        let mut npc = Npc::new(cfg, entity_id, strategy);

        assert!(matches!(npc.select_action(), NpcAction::Wait));
        npc.ticks_alive = 1;
        assert!(matches!(npc.select_action(), NpcAction::Think));
        npc.ticks_alive = 2;
        assert!(matches!(npc.select_action(), NpcAction::Wait));
    }

    #[test]
    fn npc_tick_updates_memory() {
        let mut world = World::new();
        let mut npc_entity = Entity::new("npc", EntityKind::Npc);
        npc_entity.position = [0.0; 3];
        let npc_eid = npc_entity.id;
        world.spawn(npc_entity);

        let mut nearby = Entity::new("target", EntityKind::Prop);
        nearby.position = [5.0, 0.0, 0.0];
        world.spawn(nearby);

        let cfg = NpcConfig {
            id: NpcId::new(),
            name: "npc".into(),
            personality_prompt: String::new(),
            perception_radius: 50.0,
            memory_capacity: 100,
        };
        let mut npc = Npc::new(cfg, npc_eid, ReasoningStrategy::Random);
        let action = npc.tick(&world, 1).unwrap();

        assert!(matches!(action, NpcAction::Wait));
        assert_eq!(npc.ticks_alive, 1);
        assert!(npc.memory.len() >= 2);
    }

    #[test]
    fn npc_serde_roundtrip() {
        let cfg = make_npc_config();
        let entity_id = EntityId::new();
        let npc = Npc::new(cfg, entity_id, ReasoningStrategy::Random);
        let json = serde_json::to_string(&npc).unwrap();
        let back: Npc = serde_json::from_str(&json).unwrap();
        assert_eq!(back.config.name, "WOPR");
        assert_eq!(back.entity_id, entity_id);
    }

    #[test]
    fn reasoning_strategy_serde_roundtrip() {
        let strategies = vec![
            ReasoningStrategy::Random,
            ReasoningStrategy::Scripted {
                actions: vec![NpcAction::Wait],
            },
            ReasoningStrategy::RuleBased {
                rules: vec![NpcRule {
                    condition: "always".into(),
                    action: NpcAction::Wait,
                    priority: 0,
                }],
            },
            ReasoningStrategy::AiDriven {
                model: "claude".into(),
            },
        ];
        for s in strategies {
            let json = serde_json::to_string(&s).unwrap();
            let _back: ReasoningStrategy = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn memory_entry_serde_roundtrip() {
        let entries = vec![
            MemoryEntry::Perceived {
                tick: 1,
                description: "saw a chair".into(),
            },
            MemoryEntry::Acted {
                tick: 2,
                action: NpcAction::Wait,
            },
            MemoryEntry::Received {
                tick: 3,
                source: "radio".into(),
                content: "hello".into(),
            },
            MemoryEntry::MoodChanged {
                tick: 4,
                description: "felt happy".into(),
            },
            MemoryEntry::Custom {
                tick: 5,
                kind: "test".into(),
                payload: serde_json::json!({"foo": 1}),
            },
        ];
        for entry in entries {
            let json = serde_json::to_string(&entry).unwrap();
            let _back: MemoryEntry = serde_json::from_str(&json).unwrap();
        }
    }
}

#[cfg(all(test, feature = "npc"))]
mod bhava_tests {
    use super::*;
    use crate::world::Entity;

    #[test]
    fn npc_has_emotional_state() {
        let cfg = NpcConfig::new("test");
        let npc = Npc::new(cfg, EntityId::new(), ReasoningStrategy::Random);
        assert_eq!(npc.mood_state(), bhava::mood::MoodState::Calm);
        assert!(npc.mood().intensity() < 0.01);
    }

    #[test]
    fn npc_stimulate_and_classify() {
        let cfg = NpcConfig::new("test");
        let mut npc = Npc::new(cfg, EntityId::new(), ReasoningStrategy::Random);

        npc.stimulate(bhava::mood::Emotion::Joy, 0.8, 1);
        assert_eq!(npc.mood_state(), bhava::mood::MoodState::Euphoric);
        assert!(!npc.memory.is_empty());
    }

    #[test]
    fn npc_apply_mood_trigger() {
        let cfg = NpcConfig::new("guard");
        let mut npc = Npc::new(cfg, EntityId::new(), ReasoningStrategy::Random);

        let trigger = bhava::mood::trigger_threatened();
        npc.apply_mood_trigger(&trigger, 1);

        // Should have arousal, reduced trust, etc.
        assert!(npc.mood().arousal > 0.0);
        assert!(npc.mood().trust < 0.0);
    }

    #[test]
    fn npc_relationships() {
        let cfg = NpcConfig::new("alice");
        let mut npc = Npc::new(cfg, EntityId::new(), ReasoningStrategy::Random);

        npc.record_interaction("bob", 0.5, 0.3);
        let rel = npc.relationship_to("bob").unwrap();
        assert!(rel.is_positive());
        assert!(rel.affinity > 0.0);
        assert!(rel.trust > 0.5);

        assert_eq!(npc.allies().len(), 1);
        assert!(npc.rivals().is_empty());

        npc.record_interaction("eve", -0.8, -0.3);
        assert_eq!(npc.rivals().len(), 1);
    }

    #[test]
    fn npc_emotional_baseline() {
        let cfg = NpcConfig::new("cheerful");
        let baseline = bhava::mood::MoodVector {
            joy: 0.5,
            arousal: 0.2,
            ..Default::default()
        };
        let npc = Npc::new(cfg, EntityId::new(), ReasoningStrategy::Random)
            .with_emotional_baseline(baseline);

        assert!((npc.mood().joy - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn npc_tick_with_emotions() {
        let mut world = World::new();
        let mut npc_entity = Entity::new("guard", EntityKind::Npc);
        npc_entity.position = [0.0; 3];
        let npc_eid = npc_entity.id;
        world.spawn(npc_entity);

        // Place a projectile nearby — should trigger threat response.
        let mut projectile = Entity::new("arrow", EntityKind::Projectile);
        projectile.position = [5.0, 0.0, 0.0];
        world.spawn(projectile);

        let cfg = NpcConfig::new("guard").with_perception_radius(50.0);
        let mut npc = Npc::new(cfg, npc_eid, ReasoningStrategy::Random);
        npc.tick(&world, 1).unwrap();

        // Should have elevated arousal from seeing the projectile.
        assert!(npc.mood().arousal > 0.0);
    }

    #[test]
    fn mood_contagion_between_npcs() {
        let mut world = World::new();

        // Create two NPCs near each other.
        let mut e1 = Entity::new("happy", EntityKind::Npc);
        e1.position = [0.0; 3];
        let eid1 = e1.id;
        world.spawn(e1);

        let mut e2 = Entity::new("neutral", EntityKind::Npc);
        e2.position = [5.0, 0.0, 0.0];
        let eid2 = e2.id;
        world.spawn(e2);

        let mut npc1 = Npc::new(
            NpcConfig::new("happy").with_perception_radius(50.0),
            eid1,
            ReasoningStrategy::Random,
        );
        // Make npc1 very happy.
        npc1.stimulate(bhava::mood::Emotion::Joy, 0.8, 0);
        // Establish a positive relationship so contagion flows.
        npc1.record_interaction("neutral", 0.7, 0.5);

        let mut npc2 = Npc::new(
            NpcConfig::new("neutral").with_perception_radius(50.0),
            eid2,
            ReasoningStrategy::Random,
        );
        npc2.record_interaction("happy", 0.7, 0.5);

        let mut npcs = vec![npc1, npc2];
        apply_mood_contagion(&mut npcs, &world);

        // npc2 should have picked up some joy from npc1.
        assert!(npcs[1].mood().joy > 0.0);
    }
}
