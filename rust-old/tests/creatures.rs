//! Creatures that live by their instincts, in a running simulation.
#![cfg(feature = "creature")]

use joshua::creature::{CreatureState, FOOD, THREAT, WATER};
use joshua::*;

struct Habitat {
    sim: Simulation,
    npcs: Vec<Npc>,
    creatures: Vec<CreatureState>,
}

impl Habitat {
    fn new() -> Self {
        let mut sim = Simulation::new(SimulationConfig::new().with_tick_rate_hz(20)).unwrap();
        sim.start().unwrap();
        Self {
            sim,
            npcs: vec![],
            creatures: vec![],
        }
    }

    /// A creature that wants nothing.
    fn add_creature(&mut self, name: &str, x: f64) -> usize {
        let mut entity = Entity::new(name, EntityKind::Npc);
        entity.id = self.sim.next_entity_id();
        entity.position[0] = x;
        let id = self.sim.spawn(entity);
        let npc = Npc::new(NpcConfig::new(name), id, ReasoningStrategy::Random);
        self.npcs.push(npc.with_tick_secs(self.sim.config().dt()));
        let mut creature = CreatureState::new();
        for instinct in &mut creature.instincts {
            instinct.drive = DriveLevel::new(0.0);
        }
        self.creatures.push(creature);
        self.npcs.len() - 1
    }

    fn add(&mut self, name: &str, kind: EntityKind, tag: &str, x: f64) -> EntityId {
        let mut entity = Entity::new(name, kind);
        entity.id = self.sim.next_entity_id();
        entity.position[0] = x;
        entity.tags.push(tag.into());
        self.sim.spawn(entity)
    }

    /// Live for some seconds. Returns what the creatures have begun, with names of targets.
    fn live(&mut self, secs: u64) -> Vec<String> {
        let mut log = vec![];
        for _ in 0..secs * 20 {
            for (creature, npc) in self.creatures.iter_mut().zip(&mut self.npcs) {
                creature.act(npc, &mut self.sim).unwrap();
            }
            self.sim.tick_npcs(&mut self.npcs).unwrap();
            for event in self.sim.step().unwrap().events {
                if let TickEvent::NpcAction {
                    action: NpcAction::Interact { target },
                    ..
                } = event
                {
                    let target = EntityId(target.parse().unwrap());
                    let name = self.sim.world().get(target).unwrap().name.clone();
                    if log.last() != Some(&name) {
                        log.push(name);
                    }
                }
            }
        }
        log
    }

    fn position(&self, creature: usize) -> [f64; 3] {
        let id = self.npcs[creature].entity_id;
        self.sim.world().get(id).unwrap().position
    }

    fn distance(&self, creature: usize, other: EntityId) -> f64 {
        let world = self.sim.world();
        let creature = world.get(self.npcs[creature].entity_id).unwrap();
        creature.distance_to(world.get(other).unwrap())
    }
}

#[test]
fn creature_eats_and_then_drinks_until_it_has_had_enough() {
    let mut habitat = Habitat::new();
    let deer = habitat.add_creature("deer", 0.0);
    habitat.add("berries", EntityKind::Prop, FOOD, 9.0);
    habitat.add("far berries", EntityKind::Prop, FOOD, -30.0);
    habitat.add("pond", EntityKind::Prop, WATER, -6.0);
    habitat.creatures[deer].set_drive(InstinctType::Hunger, 0.95);
    habitat.creatures[deer].set_drive(InstinctType::Thirst, 0.5);

    // It does not run to and fro.
    assert_eq!(habitat.live(12), ["berries", "pond"]);
    let creature = &habitat.creatures[deer];
    assert!(creature.drive(InstinctType::Hunger) < 0.75);
    assert!(creature.drive(InstinctType::Thirst) < 0.5);
}

#[test]
fn creature_searches_for_what_it_does_not_see() {
    let mut habitat = Habitat::new();
    let deer = habitat.add_creature("deer", 0.0);
    habitat.npcs[deer].config.perception_radius = 8.0;
    for i in 0..12 {
        let angle = f64::from(i) * std::f64::consts::TAU / 12.0;
        let id = habitat.add("berries", EntityKind::Prop, FOOD, 0.0);
        let place = [angle.cos() * 20.0, 0.0, angle.sin() * 20.0];
        let world = habitat.sim.world_mut();
        world.move_entity(id, place.into()).unwrap();
    }
    habitat.creatures[deer].set_drive(InstinctType::Hunger, 1.0);
    assert!(habitat.live(60).contains(&"berries".to_owned()));
}

#[test]
fn creature_flees_from_threats_and_calms_down() {
    for (kind, tag) in [(EntityKind::Projectile, ""), (EntityKind::Player, THREAT)] {
        let mut habitat = Habitat::new();
        let deer = habitat.add_creature("deer", 0.0);
        let danger = habitat.add("danger", kind, tag, 5.0);
        // Fear is stronger than hunger.
        habitat.add("berries", EntityKind::Prop, FOOD, 7.0);
        habitat.creatures[deer].set_drive(InstinctType::Hunger, 1.0);
        habitat.live(2);
        assert_eq!(habitat.creatures[deer].survival, SurvivalState::Fleeing);
        assert!(
            habitat.position(deer)[0] < -5.0,
            "{:?}",
            habitat.position(deer)
        );
        habitat.live(20);
        assert!(habitat.distance(deer, danger) > 50.0);

        // Out of sight, it thinks of food again after a while.
        habitat.sim.despawn(danger);
        habitat.live(4);
        assert_eq!(habitat.creatures[deer].survival, SurvivalState::Stressed);
        assert!(habitat.creatures[deer].drive(InstinctType::Fear) < 0.21);
    }
}

#[test]
fn creature_on_top_of_a_threat_gets_away() {
    let mut habitat = Habitat::new();
    let deer = habitat.add_creature("deer", 0.0);
    let trap = habitat.add("trap", EntityKind::Prop, THREAT, 0.0);
    habitat.live(5);
    assert!(habitat.distance(deer, trap) > 10.0);
}

#[test]
fn strong_and_aggressive_creature_fights() {
    let mut habitat = Habitat::new();
    let bear = habitat.add_creature("bear", 0.0);
    habitat.add("hunter", EntityKind::Player, THREAT, 10.0);
    let creature = &mut habitat.creatures[bear];
    creature.set_drive(InstinctType::Aggression, 1.0);
    (creature.relative_size, creature.dominance, creature.agility) = (2.0, 1.0, 0.3);
    assert_eq!(habitat.live(5), ["hunter"]);
    assert_eq!(habitat.creatures[bear].survival, SurvivalState::Fighting);
}

#[test]
fn slow_creature_freezes() {
    let mut habitat = Habitat::new();
    let hedgehog = habitat.add_creature("hedgehog", 0.0);
    habitat.add("fox", EntityKind::Player, THREAT, 5.0);
    let creature = &mut habitat.creatures[hedgehog];
    (creature.agility, creature.relative_size, creature.dominance) = (0.0, 0.0, 0.9);
    habitat.live(3);
    assert_eq!(habitat.position(hedgehog), [0.0; 3]);
    assert_eq!(
        habitat.creatures[hedgehog].survival,
        SurvivalState::Freezing
    );
}

#[test]
fn creatures_seek_company_and_rest() {
    let mut habitat = Habitat::new();
    let (a, b) = (
        habitat.add_creature("a", 0.0),
        habitat.add_creature("b", 10.0),
    );
    habitat.creatures[a].set_drive(InstinctType::Social, 0.9);
    habitat.creatures[b].set_drive(InstinctType::Rest, 0.9);
    let other = habitat.npcs[b].entity_id;
    // Before they get hungry.
    habitat.live(4);
    assert!(habitat.distance(a, other) <= 4.0);
    assert!(habitat.creatures[a].drive(InstinctType::Social) < 0.6);
    assert_eq!(habitat.position(b), [10.0, 0.0, 0.0]);
    assert!(habitat.creatures[b].drive(InstinctType::Rest) < 0.4);
}

#[test]
fn curious_creature_looks_at_everything_once() {
    let mut habitat = Habitat::new();
    let cat = habitat.add_creature("cat", 0.0);
    habitat.add("ball", EntityKind::Prop, "", 5.0);
    let vase = habitat.add("vase", EntityKind::Prop, "", 12.0);
    habitat.creatures[cat].set_drive(InstinctType::Curiosity, 1.0);
    habitat.live(5);
    // It has nothing else to look at, and walks on.
    assert!(habitat.distance(cat, vase) < 4.0);
    assert!(habitat.creatures[cat].drive(InstinctType::Curiosity) < 0.4);
}

#[test]
fn content_creature_does_nothing() {
    let mut habitat = Habitat::new();
    let sloth = habitat.add_creature("sloth", 0.0);
    habitat.add("berries", EntityKind::Prop, FOOD, 5.0);
    habitat.live(1);
    assert_eq!(habitat.creatures[sloth].survival, SurvivalState::Thriving);
    habitat.live(5);
    assert_eq!(habitat.position(sloth), [0.0; 3]);
}

#[test]
fn drives_grow_with_time_and_not_with_ticks() {
    let hunger = |hz: u32| {
        let mut sim = Simulation::new(SimulationConfig::new().with_tick_rate_hz(hz)).unwrap();
        let id = sim.spawn(Entity::new("deer", EntityKind::Npc));
        let npc = Npc::new(NpcConfig::new("deer"), id, ReasoningStrategy::Random);
        let npc = npc.with_tick_secs(sim.config().dt());
        let mut creature = CreatureState::new();
        creature.set_drive(InstinctType::Hunger, 0.0);
        for _ in 0..hz * 5 {
            creature.tick(&npc, sim.world());
        }
        creature.drive(InstinctType::Hunger)
    };
    assert!((hunger(10) - 0.3).abs() < 1e-3);
    assert!((hunger(10) - hunger(120)).abs() < 1e-3);
}

#[cfg(feature = "npc")]
#[test]
fn rivals_are_threats() {
    let mut habitat = Habitat::new();
    let deer = habitat.add_creature("deer", 0.0);
    habitat.add_creature("wolf", 5.0);
    habitat.live(1);
    assert_eq!(habitat.position(deer), [0.0; 3]);
    habitat.npcs[deer].record_interaction("wolf", -0.9, -0.5);
    habitat.live(2);
    assert!(habitat.position(deer)[0] < -5.0);
}

#[test]
fn life_is_reproducible_also_after_saving() {
    let start = || {
        let mut habitat = Habitat::new();
        for i in 0..5 {
            let creature = habitat.add_creature(&format!("deer_{i}"), f64::from(i) * 7.0);
            habitat.creatures[creature].set_drive(InstinctType::Hunger, 0.2 * i as f32);
        }
        habitat.add("berries", EntityKind::Prop, FOOD, 40.0);
        habitat.add("pond", EntityKind::Prop, WATER, -40.0);
        habitat.add("wolf", EntityKind::Player, THREAT, 60.0);
        habitat
    };
    let save = |h: &Habitat| serde_json::to_string(&(&h.sim, &h.npcs, &h.creatures)).unwrap();
    let (mut a, mut b) = (start(), start());
    a.live(30);
    b.live(15);
    let (sim, npcs, creatures) = serde_json::from_str(&save(&b)).unwrap();
    let mut b = Habitat {
        sim,
        npcs,
        creatures,
    };
    b.live(15);
    // NPC IDs are random here.
    for (a, b) in a.npcs.iter_mut().zip(&b.npcs) {
        a.config.id = b.config.id;
    }
    assert!(save(&a) == save(&b));
}
