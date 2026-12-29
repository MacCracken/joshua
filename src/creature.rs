//! Creature behavior — instinct-driven NPC behaviors via jantu.
//!
//! Wraps jantu's ethology engine (instincts, survival responses, social hierarchy,
//! swarm behavior) for use with joshua NPCs. Requires the `creature` feature.

#[cfg(feature = "creature")]
mod inner {
    use serde::{Deserialize, Serialize};
    use tracing::trace;

    use crate::npc::{Npc, NpcAction};
    use crate::world::{EntityKind, World};

    // -----------------------------------------------------------------------
    // CreatureState
    // -----------------------------------------------------------------------

    /// Creature-level state layered onto an NPC — instincts, survival, social role.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[non_exhaustive]
    pub struct CreatureState {
        /// Active instincts and their drive levels.
        pub instincts: Vec<jantu::Instinct>,
        /// Current survival state.
        pub survival: jantu::SurvivalState,
        /// Social role within a group.
        pub social_role: jantu::SocialRole,
        /// Dominance score (0.0 = bottom, 1.0 = top).
        pub dominance: f32,
    }

    impl Default for CreatureState {
        fn default() -> Self {
            Self::new()
        }
    }

    impl CreatureState {
        /// Create a default creature state with neutral instincts.
        #[must_use]
        pub fn new() -> Self {
            Self {
                instincts: vec![
                    jantu::Instinct::new(jantu::InstinctType::Hunger),
                    jantu::Instinct::new(jantu::InstinctType::Thirst),
                    jantu::Instinct::new(jantu::InstinctType::Fear),
                    jantu::Instinct::new(jantu::InstinctType::Curiosity),
                    jantu::Instinct::new(jantu::InstinctType::Social),
                    jantu::Instinct::new(jantu::InstinctType::Rest),
                ],
                survival: jantu::SurvivalState::Stable,
                social_role: jantu::SocialRole::Beta,
                dominance: 0.5,
            }
        }

        /// Set a drive level for a specific instinct. Adds the instinct if the creature does
        /// not have it yet.
        pub fn set_drive(&mut self, instinct_type: jantu::InstinctType, level: f32) {
            let index = self
                .instincts
                .iter()
                .position(|i| i.instinct_type == instinct_type)
                .unwrap_or_else(|| {
                    self.instincts.push(jantu::Instinct::new(instinct_type));
                    self.instincts.len() - 1
                });
            let inst = &mut self.instincts[index];
            inst.drive = jantu::DriveLevel::new(level);
            inst.update_priority();
        }

        /// Get the drive level for a specific instinct.
        #[must_use]
        pub fn drive(&self, instinct_type: jantu::InstinctType) -> f32 {
            self.instincts
                .iter()
                .find(|i| i.instinct_type == instinct_type)
                .map(|i| i.drive.value())
                .unwrap_or(0.0)
        }

        /// Get the dominant instinct (highest priority drive).
        #[must_use]
        pub fn dominant_instinct(&self) -> Option<&jantu::Instinct> {
            jantu::instinct::dominant_instinct(&self.instincts)
        }

        /// Select an NPC action based on the dominant instinct.
        #[must_use]
        pub fn instinct_action(&self) -> NpcAction {
            let Some(dominant) = self.dominant_instinct() else {
                return NpcAction::Wait;
            };
            match dominant.instinct_type {
                jantu::InstinctType::Hunger | jantu::InstinctType::Thirst => {
                    // Seek resources — for now, just move/interact.
                    NpcAction::Think
                }
                jantu::InstinctType::Fear => {
                    // Flee — would need pathfinding to a safe zone.
                    NpcAction::Think
                }
                jantu::InstinctType::Aggression => NpcAction::Think,
                jantu::InstinctType::Curiosity => NpcAction::Think,
                jantu::InstinctType::Social => NpcAction::Think,
                jantu::InstinctType::Rest => NpcAction::Wait,
                _ => NpcAction::Wait,
            }
        }

        /// Tick the creature state: decay drives, evaluate survival.
        pub fn tick(&mut self, npc: &Npc, world: &World) {
            // Increase drives over time (hunger, thirst grow).
            for inst in &mut self.instincts {
                match inst.instinct_type {
                    jantu::InstinctType::Hunger | jantu::InstinctType::Thirst => {
                        inst.drive = jantu::DriveLevel::new(inst.drive.value() + 0.001);
                        inst.update_priority();
                    }
                    jantu::InstinctType::Rest => {
                        inst.drive = jantu::DriveLevel::new(inst.drive.value() + 0.0005);
                        inst.update_priority();
                    }
                    _ => {}
                }
            }

            // Check for threats — nearby projectiles.
            if let Ok(perception) = npc.perceive(world, 0) {
                let threats = perception
                    .visible_entities
                    .iter()
                    .any(|e| e.kind == EntityKind::Projectile);
                if threats {
                    // A threat must not calm down a creature that was more afraid already.
                    let fear = self.drive(jantu::InstinctType::Fear);
                    self.set_drive(jantu::InstinctType::Fear, fear.max(0.8));
                    self.survival = jantu::SurvivalState::Threatened;
                } else if self.survival == jantu::SurvivalState::Threatened {
                    // No more threats — de-escalate.
                    let fear = self.drive(jantu::InstinctType::Fear);
                    self.set_drive(jantu::InstinctType::Fear, (fear - 0.1).max(0.0));
                    if fear < 0.2 {
                        self.survival = jantu::SurvivalState::Stable;
                    }
                }
            }

            trace!(
                npc = %npc.config.name,
                survival = ?self.survival,
                dominant = ?self.dominant_instinct().map(|i| i.instinct_type),
                "creature tick"
            );
        }
    }
}

#[cfg(feature = "creature")]
pub use inner::*;

// Re-export jantu types for consumers.
#[cfg(feature = "creature")]
pub use jantu::{
    DriveLevel, Instinct, InstinctType, SocialRole, SurvivalState, SwarmBehavior,
    instinct::dominant_instinct,
};

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(all(test, feature = "creature"))]
mod tests {
    use super::*;
    use crate::npc::NpcAction;

    #[test]
    fn creature_state_defaults() {
        let state = CreatureState::new();
        assert_eq!(state.survival, jantu::SurvivalState::Stable);
        assert_eq!(state.social_role, jantu::SocialRole::Beta);
        assert_eq!(state.instincts.len(), 6);
    }

    #[test]
    fn creature_set_get_drive() {
        let mut state = CreatureState::new();
        state.set_drive(jantu::InstinctType::Hunger, 0.8);
        assert!((state.drive(jantu::InstinctType::Hunger) - 0.8).abs() < 0.01);
    }

    #[test]
    fn creature_dominant_instinct() {
        let mut state = CreatureState::new();
        state.set_drive(jantu::InstinctType::Fear, 0.9);
        let dominant = state.dominant_instinct().unwrap();
        assert_eq!(dominant.instinct_type, jantu::InstinctType::Fear);
    }

    #[test]
    fn creature_instinct_action() {
        let mut state = CreatureState::new();
        state.set_drive(jantu::InstinctType::Rest, 0.9);
        assert!(matches!(state.instinct_action(), NpcAction::Wait));
    }

    #[test]
    fn creature_state_serde_roundtrip() {
        let state = CreatureState::new();
        let json = serde_json::to_string(&state).unwrap();
        let back: CreatureState = serde_json::from_str(&json).unwrap();
        assert_eq!(back.instincts.len(), 6);
        assert_eq!(back.survival, jantu::SurvivalState::Stable);
    }

    #[test]
    fn creature_tick_drives_increase() {
        use crate::npc::{Npc, NpcConfig, ReasoningStrategy};
        use crate::world::{Entity, EntityKind, World};

        let mut world = World::new();
        let mut e = Entity::new("creature", EntityKind::Npc);
        e.position = [0.0; 3];
        let eid = e.id;
        world.spawn(e);

        let npc = Npc::new(NpcConfig::new("creature"), eid, ReasoningStrategy::Random);

        let mut state = CreatureState::new();
        let hunger_before = state.drive(jantu::InstinctType::Hunger);
        state.tick(&npc, &world);
        let hunger_after = state.drive(jantu::InstinctType::Hunger);
        assert!(hunger_after > hunger_before);
    }
}
