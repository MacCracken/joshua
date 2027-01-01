//! Creature behavior — instinct-driven NPC behaviors via jantu.
//!
//! Wraps jantu's ethology engine (instincts, survival responses, social hierarchy)
//! for use with joshua NPCs. Requires the `creature` feature.
//!
//! A [`CreatureState`] belongs to an NPC with the strategy
//! [`Random`](crate::ReasoningStrategy::Random), and decides for it in every tick:
//!
//! ```
//! # #[cfg(feature = "creature")] {
//! use joshua::creature::{CreatureState, FOOD};
//! use joshua::*;
//!
//! let mut sim = Simulation::with_defaults()?;
//! let mut berries = Entity::new("berries", EntityKind::Prop);
//! berries.position = [4.0, 0.0, 0.0];
//! berries.tags.push(FOOD.into());
//! sim.spawn(berries);
//! let deer = sim.spawn(Entity::new("deer", EntityKind::Npc));
//! let mut npcs = [Npc::new(NpcConfig::new("deer"), deer, ReasoningStrategy::Random)];
//! let mut deer = CreatureState::new();
//! deer.set_drive(InstinctType::Hunger, 0.9);
//!
//! sim.start()?;
//! for _ in 0..180 {
//!     deer.act(&mut npcs[0], &mut sim)?;
//!     sim.tick_npcs(&mut npcs)?;
//!     sim.step()?;
//! }
//! assert!(deer.drive(InstinctType::Hunger) < 0.3); // it has found them
//! # }
//! # Ok::<(), joshua::JoshuaError>(())
//! ```

/// Tag of entities that hungry creatures eat.
pub const FOOD: &str = "food";
/// Tag of entities that thirsty creatures drink from.
pub const WATER: &str = "water";
/// Tag of entities that creatures are afraid of. They also fear projectiles.
pub const THREAT: &str = "threat";

#[cfg(feature = "creature")]
mod inner {
    use hisab::DVec3;
    use jantu::InstinctType;
    use jantu::survival::{ThreatResponse, select_threat_response};
    use serde::{Deserialize, Serialize};
    use tracing::trace;

    use super::{FOOD, THREAT, WATER};
    use crate::error::Result;
    use crate::npc::{Npc, NpcAction, PerceivedEntity};
    use crate::simulation::Simulation;
    use crate::world::{EntityId, EntityKind, World};

    /// How close a creature has to be to eat, drink, fight or look at something, in units.
    const REACH: f64 = 1.5;
    /// How close creatures keep to each other.
    const COMPANY: f64 = 4.0;
    /// How far they walk at a time when they look for something.
    const WANDER: f64 = 12.0;
    /// How far they plan to run from a threat.
    const FLIGHT: f64 = 15.0;
    /// The level from which they do something about a drive. They stop when it is sated.
    const RESTLESS: f32 = 0.4;
    /// How many things they remember to have looked at.
    const MAX_KNOWN: usize = 64;

    // How fast drives change, per second.
    const HUNGER: f32 = 0.06;
    const TIREDNESS: f32 = 0.03;
    const BOREDOM: f32 = 0.02;
    const LONELINESS: f32 = 0.02;
    const EATING: f32 = 0.5;
    const RESTING: f32 = 0.2;
    const MEETING: f32 = 0.3;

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
        /// How fast it is compared with what it fears (0.0 = slow, 1.0 = fast).
        #[serde(default = "default_agility")]
        pub agility: f32,
        /// How large it is compared with what it fears (1.0 = equal, 2.0 = much larger).
        #[serde(default = "default_size")]
        pub relative_size: f32,
        /// What it is doing something about, until it has had enough.
        #[serde(default)]
        goal: Option<InstinctType>,
        /// What it has looked at already.
        #[serde(default)]
        known: Vec<EntityId>,
    }

    fn default_agility() -> f32 {
        0.7
    }

    fn default_size() -> f32 {
        0.5
    }

    impl Default for CreatureState {
        fn default() -> Self {
            Self::new()
        }
    }

    impl CreatureState {
        /// Create a default creature state with neutral instincts: all drives are at 0.5,
        /// except for fear, which has no cause yet.
        #[must_use]
        pub fn new() -> Self {
            let mut state = Self {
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
                agility: default_agility(),
                relative_size: default_size(),
                goal: None,
                known: Vec::new(),
            };
            state.set_drive(InstinctType::Fear, 0.0);
            state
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

        /// Select an NPC action based on the dominant instinct, without knowing the world: rest,
        /// or think about it.
        #[deprecated(note = "use `act`, which looks for food, flees and so on")]
        #[must_use]
        pub fn instinct_action(&self) -> NpcAction {
            match self.dominant_instinct().map(|i| i.instinct_type) {
                None | Some(InstinctType::Rest) => NpcAction::Wait,
                Some(_) => NpcAction::Think,
            }
        }

        /// Live for a tick: feel, and [`decide`](Npc::decide) what the NPC does.
        ///
        /// Call it before [`Simulation::tick_npcs`]. The creature
        ///
        /// - flees from entities with the tag [`THREAT`], projectiles and, with the `npc`
        ///   feature, rivals. Or it fights, freezes or submits, depending on its aggression,
        ///   [`agility`](Self::agility), [`relative_size`](Self::relative_size) and
        ///   [`dominance`](Self::dominance)
        /// - goes to the nearest [`FOOD`] or [`WATER`] when it is hungry or thirsty, and eats and
        ///   drinks until it is full
        /// - rests, seeks company, looks at things that it does not know yet, and starts fights
        ///   when it is aggressive
        /// - wanders around if it does not see what it is looking for
        ///
        /// It does something about a drive that has reached 0.4, until that is below 0.2.
        ///
        /// Eating and fighting are [`NpcAction::Interact`]: what happens to the other entity is
        /// up to the game.
        ///
        /// Returns an error if the NPC's entity is not in the world.
        pub fn act(&mut self, npc: &mut Npc, sim: &mut Simulation) -> Result<()> {
            let seen = npc
                .perceive(sim.world(), sim.tick_count())?
                .visible_entities;
            self.feel(npc, sim.world(), &seen);
            let action = self.choose(npc, sim, &seen);
            npc.decide(action);
            Ok(())
        }

        /// Tick the creature state: drives grow with time, and threats cause fear.
        ///
        /// [`act`](Self::act) includes this.
        pub fn tick(&mut self, npc: &Npc, world: &World) {
            if let Ok(perception) = npc.perceive(world, 0) {
                self.feel(npc, world, &perception.visible_entities);
            }
        }

        fn change_drive(&mut self, instinct_type: InstinctType, by: f32) {
            let level = self.drive(instinct_type) + by;
            self.set_drive(instinct_type, level);
        }

        fn feel(&mut self, npc: &Npc, world: &World, seen: &[PerceivedEntity]) {
            let secs = npc.tick_secs as f32;
            for i in 0..self.instincts.len() {
                let growth = match self.instincts[i].instinct_type {
                    InstinctType::Hunger | InstinctType::Thirst => HUNGER,
                    InstinctType::Rest => TIREDNESS,
                    InstinctType::Curiosity => BOREDOM,
                    InstinctType::Social => LONELINESS,
                    _ => continue,
                };
                self.change_drive(self.instincts[i].instinct_type, growth * secs);
            }

            trace!(
                npc = %npc.config.name,
                survival = ?self.survival,
                dominant = ?self.dominant_instinct().map(|i| i.instinct_type),
                "creature feels"
            );

            use jantu::SurvivalState as Survival;
            let fear = self.drive(InstinctType::Fear);
            if seen.iter().any(|e| is_threat(npc, world, e)) {
                // A threat must not calm down a creature that was more afraid already.
                self.set_drive(InstinctType::Fear, fear.max(0.8));
                if !matches!(
                    self.survival,
                    Survival::Fleeing | Survival::Fighting | Survival::Freezing
                ) {
                    self.survival = Survival::Threatened;
                }
                return;
            }
            if fear > 0.0 {
                // It takes a few seconds to calm down.
                self.set_drive(InstinctType::Fear, fear - 0.2 * secs);
            }
            let in_danger = !matches!(
                self.survival,
                Survival::Thriving | Survival::Stable | Survival::Stressed
            );
            if in_danger && fear >= 0.2 {
                self.survival = Survival::Threatened;
                return;
            }
            let needs = self.instincts.iter().map(|i| i.drive);
            self.survival = if needs.clone().any(|drive| drive.is_critical()) {
                Survival::Stressed
            } else if needs.clone().all(|drive| drive.is_sated()) {
                Survival::Thriving
            } else {
                Survival::Stable
            };
        }

        fn choose(
            &mut self,
            npc: &Npc,
            sim: &mut Simulation,
            seen: &[PerceivedEntity],
        ) -> NpcAction {
            let Some(position) = sim.world().get(npc.entity_id).map(|e| e.position_vec()) else {
                return NpcAction::Wait;
            };
            let world = sim.world();
            let threats: Vec<_> = seen.iter().filter(|e| is_threat(npc, world, e)).collect();
            if !threats.is_empty() {
                self.goal = None;
                return self.face_threats(npc, sim, position, &threats);
            }

            let secs = npc.tick_secs as f32;
            let Some(goal) = self.pick_goal() else {
                return NpcAction::Wait;
            };
            let tagged = |tag: &str| nearest(seen, |e| has_tag(world, e, tag));
            let target = match goal {
                InstinctType::Hunger | InstinctType::Thirst => {
                    let tag = if goal == InstinctType::Hunger {
                        FOOD
                    } else {
                        WATER
                    };
                    if let Some(target) = tagged(tag) {
                        if target.distance <= REACH {
                            self.change_drive(goal, -EATING * secs);
                            return use_entity(target);
                        }
                        Some(target)
                    } else {
                        None
                    }
                }
                InstinctType::Social | InstinctType::Reproduction | InstinctType::Nurturing => {
                    let other = nearest(seen, |e| e.kind == EntityKind::Npc);
                    if other.is_some_and(|e| e.distance <= COMPANY) {
                        self.change_drive(goal, -MEETING * secs);
                        return NpcAction::Wait;
                    }
                    other
                }
                InstinctType::Aggression => {
                    let victim = nearest(seen, |e| {
                        matches!(e.kind, EntityKind::Npc | EntityKind::Player)
                    });
                    if let Some(victim) = victim.filter(|e| e.distance <= REACH) {
                        self.change_drive(goal, -EATING * secs);
                        return use_entity(victim);
                    }
                    victim
                }
                InstinctType::Curiosity => {
                    let news = nearest(seen, |e| !self.known.contains(&e.entity_id));
                    if let Some(news) = news.filter(|e| e.distance <= REACH) {
                        if self.known.len() >= MAX_KNOWN {
                            self.known.remove(0);
                        }
                        self.known.push(news.entity_id);
                        self.change_drive(goal, -0.4);
                        return NpcAction::Think;
                    }
                    news
                }
                // Sleep, or hide until the fear is gone.
                InstinctType::Rest | InstinctType::Fear => {
                    if goal == InstinctType::Rest {
                        self.change_drive(goal, -RESTING * secs);
                    }
                    return NpcAction::Wait;
                }
                _ => return NpcAction::Wait,
            };
            match target {
                Some(target) => {
                    let [x, y, z] = target.position;
                    NpcAction::Move { x, y, z }
                }
                None => wander(npc, sim, position),
            }
        }

        /// What to do something about. Sticks to it until it has had enough: otherwise the
        /// creature would run to and fro between food and water.
        fn pick_goal(&mut self) -> Option<InstinctType> {
            let drive_of = |state: &Self, goal| {
                let found = state.instincts.iter().find(|i| i.instinct_type == goal);
                found.map(|i| i.drive)
            };
            if let Some(goal) = self.goal
                && let Some(drive) = drive_of(self, goal)
                && !drive.is_sated()
                && (drive.is_critical() || !self.instincts.iter().any(|i| i.drive.is_critical()))
            {
                return Some(goal);
            }
            // Not `dominant_instinct`: the priorities there end at 1, so that a creature that
            // starves would first go for a drink.
            let weights = jantu::instinct::PriorityWeights::default();
            let urgency = |i: &jantu::Instinct| i.drive.value() * weights.for_type(i.instinct_type);
            self.goal = self
                .instincts
                .iter()
                .filter(|i| i.drive.value() >= RESTLESS)
                .max_by(|a, b| urgency(a).total_cmp(&urgency(b)))
                .map(|i| i.instinct_type);
            self.goal
        }

        fn face_threats(
            &mut self,
            npc: &Npc,
            sim: &mut Simulation,
            position: DVec3,
            threats: &[&PerceivedEntity],
        ) -> NpcAction {
            use jantu::SurvivalState as Survival;
            let response = select_threat_response(
                self.drive(InstinctType::Aggression),
                self.agility,
                self.relative_size,
                self.dominance,
            );
            match response {
                ThreatResponse::Flight => {
                    self.survival = Survival::Fleeing;
                    flee(npc, sim, position, threats)
                }
                ThreatResponse::Fight => {
                    self.survival = Survival::Fighting;
                    let nearest = threats
                        .iter()
                        .min_by(|a, b| a.distance.total_cmp(&b.distance));
                    match nearest {
                        Some(threat) if threat.distance <= REACH => use_entity(threat),
                        Some(threat) => {
                            let [x, y, z] = threat.position;
                            NpcAction::Move { x, y, z }
                        }
                        None => NpcAction::Wait,
                    }
                }
                // Play dead, or show that it is no danger: both without moving.
                _ => {
                    self.survival = Survival::Freezing;
                    NpcAction::Wait
                }
            }
        }
    }

    fn use_entity(target: &PerceivedEntity) -> NpcAction {
        NpcAction::Interact {
            target: target.entity_id.to_string(),
        }
    }

    fn has_tag(world: &World, entity: &PerceivedEntity, tag: &str) -> bool {
        world.get(entity.entity_id).is_some_and(|e| e.has_tag(tag))
    }

    fn is_threat(npc: &Npc, world: &World, entity: &PerceivedEntity) -> bool {
        #[cfg(feature = "npc")]
        if entity.kind == EntityKind::Npc
            && let Some(relationship) = npc.relationship_to(&entity.name)
            && relationship.is_negative()
        {
            return true;
        }
        let _ = npc;
        entity.kind == EntityKind::Projectile || has_tag(world, entity, THREAT)
    }

    fn nearest(
        seen: &[PerceivedEntity],
        wanted: impl Fn(&PerceivedEntity) -> bool,
    ) -> Option<&PerceivedEntity> {
        seen.iter()
            .filter(|e| wanted(e))
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// Go to a place somewhere around, and from there to the next.
    fn wander(npc: &Npc, sim: &mut Simulation, position: DVec3) -> NpcAction {
        if let Some([x, y, z]) = npc.destination() {
            return NpcAction::Move { x, y, z };
        }
        let direction = random_direction(sim);
        NpcAction::move_to(position + direction * sim.rand_range(WANDER / 3.0, WANDER))
    }

    /// Run away from threats, the more from those that are near.
    fn flee(
        npc: &Npc,
        sim: &mut Simulation,
        position: DVec3,
        threats: &[&PerceivedEntity],
    ) -> NpcAction {
        let mut away = DVec3::ZERO;
        for threat in threats {
            let mut from = position - DVec3::from_array(threat.position);
            from.y = 0.0;
            away += from / from.length_squared().max(1e-6);
        }
        // Right on top of it, or in the middle between several: anywhere is fine.
        let Some(away) = away.try_normalize() else {
            let anywhere = random_direction(sim);
            return NpcAction::move_to(position + anywhere * FLIGHT);
        };
        // Keep going if that is still a good way.
        if let Some(destination) = npc.destination() {
            let way = DVec3::from_array(destination) - position;
            if way.length() > FLIGHT / 3.0 && way.normalize_or_zero().dot(away) > 0.7 {
                return NpcAction::move_to(destination.into());
            }
        }
        NpcAction::move_to(position + away * FLIGHT)
    }

    fn random_direction(sim: &mut Simulation) -> DVec3 {
        let (sin, cos) = sim.rand_range(0.0, std::f64::consts::TAU).sin_cos();
        DVec3::new(cos, 0.0, sin)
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
    #[allow(deprecated)]
    fn creature_instinct_action() {
        let mut state = CreatureState::new();
        state.set_drive(jantu::InstinctType::Rest, 0.9);
        assert!(matches!(state.instinct_action(), NpcAction::Wait));
        state.set_drive(jantu::InstinctType::Fear, 0.9);
        assert!(matches!(state.instinct_action(), NpcAction::Think));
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
