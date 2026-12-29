//! NPCs that walk, talk and remember, in a running simulation.

use joshua::*;

struct Game {
    sim: Simulation,
    npcs: Vec<Npc>,
}

impl Game {
    fn new() -> Self {
        let mut sim = Simulation::new(SimulationConfig::new().with_tick_rate_hz(10)).unwrap();
        sim.start().unwrap();
        Self { sim, npcs: vec![] }
    }

    /// An NPC that walks one unit per tick.
    fn add(&mut self, name: &str, position: [f64; 3], strategy: ReasoningStrategy) -> usize {
        let mut entity = Entity::new(name, EntityKind::Npc);
        entity.position = position;
        let id = self.sim.world_mut().spawn(entity);
        let config = NpcConfig::new(name).with_speed(10.0);
        self.npcs.push(Npc::new(config, id, strategy));
        self.npcs.len() - 1
    }

    fn tick(&mut self) -> Vec<NpcAction> {
        self.sim.tick_npcs(&mut self.npcs).unwrap();
        self.actions()
    }

    fn actions(&mut self) -> Vec<NpcAction> {
        let events = self.sim.step().unwrap().events;
        let actions = events.into_iter().map(|event| match event {
            TickEvent::NpcAction { action, .. } => action,
            other => panic!("{other:?}"),
        });
        actions.collect()
    }

    fn entity(&self, npc: usize) -> &Entity {
        self.sim.world().get(self.npcs[npc].entity_id).unwrap()
    }
}

fn go(x: f64, z: f64) -> NpcAction {
    NpcAction::Move { x, y: 0.0, z }
}

fn say(message: &str) -> NpcAction {
    NpcAction::Speak {
        message: message.into(),
    }
}

#[test]
fn npc_walks_at_its_speed_until_it_arrives() {
    let mut game = Game::new();
    let npc = game.add("a", [0.0; 3], ReasoningStrategy::Random);
    game.npcs[npc].decide(go(3.5, 0.0));

    // One decision is enough for the whole way, and is one event.
    assert_eq!(game.tick(), [go(3.5, 0.0)]);
    assert_eq!(game.entity(npc).position, [1.0, 0.0, 0.0]);
    assert_eq!(game.npcs[npc].destination(), Some([3.5, 0.0, 0.0]));
    let mut positions = vec![];
    for _ in 0..4 {
        assert!(game.tick().is_empty());
        positions.push(game.entity(npc).position[0]);
    }
    assert_eq!(positions, [2.0, 3.0, 3.5, 3.5]);
    assert_eq!(game.npcs[npc].destination(), None);
    assert_eq!(game.npcs[npc].last_action, Some(NpcAction::Wait));
}

#[test]
fn npc_faces_where_it_goes() {
    // The yaw turns -Z into the direction, as rotations about Y do.
    for (x, z) in [
        (0.0, -5.0),
        (5.0, 0.0),
        (0.0, 5.0),
        (-5.0, 0.0),
        (3.0, -4.0),
    ] {
        let mut game = Game::new();
        let npc = game.add("a", [0.0; 3], ReasoningStrategy::Random);
        game.npcs[npc].decide(go(x, z));
        game.tick();
        let yaw = game.entity(npc).rotation[1];
        let facing = hisab::DQuat::from_rotation_y(yaw) * hisab::DVec3::NEG_Z;
        assert!(
            facing.distance(hisab::DVec3::new(x, 0.0, z) / 5.0) < 1e-9,
            "{x} {z}"
        );
    }
}

#[test]
fn npc_can_change_its_mind() {
    let mut game = Game::new();
    let npc = game.add("a", [0.0; 3], ReasoningStrategy::Random);
    game.npcs[npc].decide(go(9.0, 0.0));
    game.tick();
    // It can talk while it walks.
    game.npcs[npc].decide(say("Hello"));
    assert_eq!(game.tick(), [say("Hello")]);
    assert_eq!(game.entity(npc).position[0], 2.0);
    game.npcs[npc].decide(go(2.0, 9.0));
    assert_eq!(game.tick(), [go(2.0, 9.0)]);
    assert_eq!(game.entity(npc).position, [2.0, 0.0, 1.0]);
    game.npcs[npc].decide(NpcAction::Wait);
    assert!(game.tick().is_empty());
    game.tick();
    assert_eq!(game.entity(npc).position, [2.0, 0.0, 1.0]);
}

#[test]
fn script_goes_on_after_the_npc_has_arrived() {
    let mut game = Game::new();
    let actions = vec![go(3.0, 0.0), say("here"), go(0.0, 0.0), say("there")];
    game.add("patrol", [0.0; 3], ReasoningStrategy::Scripted { actions });
    let mut log = vec![];
    for tick in 1..=9 {
        for action in game.tick() {
            log.push((tick, action));
        }
    }
    let expected = [
        (1, go(3.0, 0.0)),
        (4, say("here")),
        (5, go(0.0, 0.0)),
        (8, say("there")),
        (9, go(3.0, 0.0)),
    ];
    assert_eq!(log, expected);
}

#[test]
fn rule_is_followed_as_long_as_it_is_there() {
    let mut game = Game::new();
    let rules = vec![NpcRule::new("always", go(5.0, 0.0))];
    let npc = game.add("a", [0.0; 3], ReasoningStrategy::RuleBased { rules });
    assert_eq!(game.tick().len(), 1);
    assert_eq!(game.tick().len(), 0);
    assert_eq!(game.entity(npc).position[0], 2.0);
    game.npcs[npc].strategy = ReasoningStrategy::RuleBased { rules: vec![] };
    game.tick();
    assert_eq!(game.entity(npc).position[0], 2.0);
}

#[test]
fn speech_is_heard_by_those_around() {
    let mut game = Game::new();
    let speaker = game.add("alice", [0.0; 3], ReasoningStrategy::Random);
    let near = game.add("bob", [5.0, 0.0, 0.0], ReasoningStrategy::Random);
    let far = game.add("carol", [500.0, 0.0, 0.0], ReasoningStrategy::Random);
    game.npcs[speaker].decide(say("Shall we play a game?"));
    game.tick();
    let heard = |npc: usize| {
        let heard = game.npcs[npc].memory.iter().filter(|m| {
            matches!(m, MemoryEntry::Received { tick: 1, source, content }
                if source == "alice" && content == "Shall we play a game?")
        });
        heard.count()
    };
    assert_eq!((heard(speaker), heard(near), heard(far)), (0, 1, 0));
}

#[test]
fn memory_reaches_back_further_than_a_second() {
    let mut game = Game::new();
    let npc = game.add("guard", [0.0; 3], ReasoningStrategy::Random);
    game.add("crate", [5.0, 0.0, 0.0], ReasoningStrategy::Random);
    game.npcs[npc].memory.push(MemoryEntry::Received {
        tick: 0,
        source: "captain".into(),
        content: "Keep the gate shut".into(),
    });
    for _ in 0..1000 {
        game.tick();
    }
    let memory = &game.npcs[npc].memory;
    // The order, the crate, and waiting.
    assert_eq!(memory.len(), 3, "{memory:?}");
    assert!(matches!(
        memory.iter().next(),
        Some(MemoryEntry::Received { .. })
    ));

    // Something new is worth remembering, and so is that it is gone.
    let arrival = Entity::new("stranger", EntityKind::Player);
    let id = game.sim.world_mut().spawn(arrival);
    game.tick();
    game.sim.world_mut().despawn(id);
    game.tick();
    assert_eq!(game.npcs[npc].memory.len(), 5);
}

#[test]
fn npcs_see_the_same_world_whatever_their_order() {
    let run = |order: [&str; 2]| {
        let mut game = Game::new();
        for name in order {
            let x = if name == "a" { 0.0 } else { 51.5 };
            let npc = game.add(name, [x, 0.0, 0.0], ReasoningStrategy::Random);
            // They come into sight of each other in the first tick.
            game.npcs[npc].decide(go(25.0, 0.0));
        }
        game.tick();
        let seen = |name: &str| {
            let npc = game.npcs.iter().find(|n| n.config.name == name).unwrap();
            let seen = |m: &MemoryEntry| matches!(m, MemoryEntry::Perceived { .. });
            npc.memory.iter().any(seen)
        };
        (seen("a"), seen("b"))
    };
    assert_eq!(run(["a", "b"]), (false, false));
    assert_eq!(run(["b", "a"]), (false, false));
}

#[test]
fn absent_npcs_do_nothing() {
    let mut game = Game::new();
    let gone = game.add("gone", [0.0; 3], ReasoningStrategy::Random);
    let asleep = game.add("asleep", [0.0; 3], ReasoningStrategy::Random);
    let here = game.add("here", [0.0; 3], ReasoningStrategy::Random);
    let id = game.npcs[gone].entity_id;
    game.sim.world_mut().despawn(id);
    let id = game.npcs[asleep].entity_id;
    game.sim.world_mut().get_mut(id).unwrap().active = false;
    for npc in &mut game.npcs {
        npc.decide(go(5.0, 0.0));
    }
    assert_eq!(game.tick().len(), 1);
    assert_eq!(game.entity(asleep).position[0], 0.0);
    assert_eq!(game.entity(here).position[0], 1.0);
    assert_eq!(game.npcs[asleep].ticks_alive, 0);

    game.sim.pause().unwrap();
    assert!(game.sim.tick_npcs(&mut game.npcs).is_err());
}

#[test]
fn impossible_moves_do_no_harm() {
    let mut game = Game::new();
    let npc = game.add("a", [0.0; 3], ReasoningStrategy::Random);
    game.npcs[npc].decide(NpcAction::Move {
        x: f64::NAN,
        y: 0.0,
        z: 0.0,
    });
    assert!(game.tick().is_empty());
    assert_eq!(game.entity(npc).position, [0.0; 3]);
    assert!(game.npcs[npc].walk([[0.0, f64::INFINITY, 0.0]]).is_err());
    for speed in [0.0, -1.0, f64::NAN] {
        game.npcs[npc].config.speed = speed;
        game.npcs[npc].decide(go(1.0, 0.0));
        game.tick();
        assert_eq!(game.entity(npc).position, [0.0; 3], "{speed}");
    }
}

#[test]
fn unreachable_places_are_remembered_and_tried_again_later() {
    let mut game = Game::new();
    let rules = vec![NpcRule::new("always", go(5.0, 0.0))];
    let npc = game.add("a", [0.0; 3], ReasoningStrategy::RuleBased { rules });
    let asked = std::cell::Cell::new(0);
    let open = std::cell::Cell::new(false);
    let run = |game: &mut Game, ticks: usize| {
        for _ in 0..ticks {
            let route = |_, to| {
                asked.set(asked.get() + 1);
                open.get().then(|| vec![to])
            };
            game.sim.tick_npcs_on(&mut game.npcs, route).unwrap();
            game.actions();
        }
    };
    run(&mut game, 50);
    assert_eq!(asked.get(), 1);
    let blocked =
        |m: &&MemoryEntry| matches!(m, MemoryEntry::Custom { kind, .. } if kind == "no way");
    assert_eq!(game.npcs[npc].memory.iter().filter(blocked).count(), 1);
    open.set(true);
    run(&mut game, 60);
    assert_eq!(game.entity(npc).position[0], 5.0);
}

#[test]
fn walking_survives_saving() {
    let mut game = Game::new();
    let npc = game.add("a", [0.0; 3], ReasoningStrategy::Random);
    game.npcs[npc].decide(go(5.0, 0.0));
    game.tick();
    let json = serde_json::to_string(&(&game.sim, &game.npcs)).unwrap();
    let (sim, npcs) = serde_json::from_str(&json).unwrap();
    let mut copy = Game { sim, npcs };
    copy.tick();
    game.tick();
    assert_eq!(copy.entity(npc).position, game.entity(npc).position);
    assert_eq!(copy.entity(npc).position[0], 2.0);
}

#[test]
fn speed_comes_from_the_scene() {
    let scene = "name = 's'\n[[entities]]\nname = 'e'\nkind = 'Npc'\n[entities.npc]\npersonality_prompt = ''\nspeed = ";
    let mut sim = Simulation::with_defaults().unwrap();
    let fast = SceneDefinition::from_toml(&format!("{scene}7.5")).unwrap();
    assert_eq!(sim.load_scene(&fast).unwrap()[0].config.speed, 7.5);
    for bad in ["-1.0", "nan", "inf"] {
        let scene = SceneDefinition::from_toml(&format!("{scene}{bad}")).unwrap();
        assert!(scene.validate().is_err(), "{bad}");
    }
}

#[cfg(feature = "navigation")]
#[test]
fn npc_finds_the_way_around_a_wall() {
    let mut navigator = Navigator::new(20, 20, 1.0, [0.0; 3]);
    // A wall along z = 10, open at the right end.
    for x in 0..18 {
        navigator.block(GridPos::new(x, 10));
    }
    let mut game = Game::new();
    let npc = game.add("a", [2.2, 1.0, 2.7], ReasoningStrategy::Random);
    game.npcs[npc].decide(NpcAction::Move {
        x: 3.3,
        y: 1.0,
        z: 17.1,
    });
    let mut length = 0;
    loop {
        let route = |from, to| navigator.route(from, to);
        game.sim.tick_npcs_on(&mut game.npcs, route).unwrap();
        game.actions();
        let position = game.entity(npc).position;
        let cell = navigator.world_to_grid(position);
        assert!(
            navigator.grid().is_walkable(cell.x, cell.y),
            "in the wall at {position:?}"
        );
        assert_eq!(position[1], 1.0);
        length += 1;
        if game.npcs[npc].destination().is_none() {
            break;
        }
        assert!(length < 100);
    }
    assert_eq!(game.entity(npc).position, [3.3, 1.0, 17.1]);
    assert!(length > 30, "that was no way around: {length}");

    // Behind a closed wall.
    navigator.block(GridPos::new(18, 10));
    navigator.block(GridPos::new(19, 10));
    assert!(navigator.route([3.3, 1.0, 17.1], [2.2, 1.0, 2.7]).is_none());
}
