//! NPC (Non-Player Character) types — identity, configuration, and actions.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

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

#[cfg(test)]
mod tests {
    use super::*;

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
        let cfg = NpcConfig {
            id: NpcId::new(),
            name: "WOPR".into(),
            personality_prompt: "You are a military computer.".into(),
            perception_radius: 50.0,
            memory_capacity: 100,
        };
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
}
