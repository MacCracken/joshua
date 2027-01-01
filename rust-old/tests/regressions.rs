//! What the audit of 0.1.0 found. Every test here fails on the code before it. They only use
//! API that it had, so that this can be checked.

use joshua::*;

fn entity(name: &str, kind: EntityKind, x: f64) -> Entity {
    let mut entity = Entity::new(name, kind);
    entity.position = [x, 0.0, 0.0];
    entity
}

fn names(entities: Vec<&Entity>) -> Vec<String> {
    entities.into_iter().map(|e| e.name.clone()).collect()
}

fn expected_names(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("e{i}")).collect()
}

fn world_of(count: usize) -> World {
    let mut world = World::new();
    for i in 0..count {
        world.spawn(entity(&format!("e{i}"), EntityKind::Prop, i as f64));
    }
    world
}

// --- World ---

#[test]
fn world_order_is_spawn_order() {
    let world = world_of(50);
    let expected = expected_names(50);
    assert_eq!(names(world.entities().collect()), expected);
    assert_eq!(names(world.query_kind(&EntityKind::Prop)), expected);
    assert_eq!(names(world.query_radius(hisab::DVec3::ZERO, 1e3)), expected);
    assert_eq!(names(world.snapshot(0).entities.iter().collect()), expected);
}

#[test]
fn world_order_survives_saving() {
    let world = world_of(50);
    let value = serde_json::to_value(&world).unwrap();
    let back: World = serde_json::from_value(value).unwrap();
    assert_eq!(names(back.entities().collect()), expected_names(50));
}

#[test]
fn indexed_query_sees_moves_through_get_mut() {
    let mut world = world_of(3);
    let id = world.entities().find(|e| e.name == "e0").unwrap().id;
    world.rebuild_spatial_index();
    world.get_mut(id).unwrap().position = [500.0, 0.0, 0.0];
    let near = world.query_radius_indexed(hisab::DVec3::new(500.0, 0.0, 0.0), 1.0);
    assert_eq!(names(near), ["e0"]);
}

#[test]
fn indexed_query_is_exact_far_from_the_origin() {
    // An f32 cannot tell these positions apart: near 1e9 its values are 64 apart.
    let mut world = World::new();
    world.spawn(entity("near", EntityKind::Prop, 1e9 + 1.0));
    world.spawn(entity("far", EntityKind::Prop, 1e9 + 20.0));
    world.rebuild_spatial_index();
    let hits = world.query_radius_indexed(hisab::DVec3::new(1e9, 0.0, 0.0), 5.0);
    assert_eq!(names(hits), ["near"]);
}

#[test]
fn negative_radius_finds_nothing() {
    assert!(
        world_of(3)
            .query_radius(hisab::DVec3::ZERO, -5.0)
            .is_empty()
    );
}

#[test]
fn properties_are_saved_in_order() {
    let mut entity = Entity::new("e", EntityKind::Prop);
    for i in 10..40 {
        entity.properties.insert(format!("k{i}"), i.into());
    }
    let json = serde_json::to_string(&entity).unwrap();
    let positions: Vec<_> = (10..40).map(|i| json.find(&format!("k{i}"))).collect();
    assert!(positions.is_sorted());
}

// --- Simulation ---

#[test]
fn loaded_simulation_continues_with_the_same_random_numbers() {
    let mut original = Simulation::new(SimulationConfig::new().with_seed(7)).unwrap();
    original.start().unwrap();
    for _ in 0..5 {
        original.step().unwrap();
        original.rand_u32();
    }
    let json = serde_json::to_string(&original).unwrap();
    let mut loaded: Simulation = serde_json::from_str(&json).unwrap();
    for _ in 0..10 {
        assert_eq!(loaded.rand_u32(), original.rand_u32());
    }
}

#[test]
fn invalid_config_is_rejected_when_loading() {
    let mut json = serde_json::to_value(Simulation::with_defaults().unwrap()).unwrap();
    json["config"]["tick_rate_hz"] = 0.into();
    assert!(serde_json::from_value::<Simulation>(json).is_err());
}

#[test]
fn zero_max_ticks_runs_no_tick() {
    let config = SimulationConfig::new().with_max_ticks(Some(0));
    let mut sim = Simulation::new(config).unwrap();
    sim.start().unwrap();
    assert!(sim.run_to_completion().unwrap().is_empty());
    assert_eq!(sim.state(), SimulationState::Complete);
}

#[test]
fn running_an_idle_or_paused_simulation_is_an_error() {
    let config = SimulationConfig::new().with_max_ticks(Some(5));
    let mut sim = Simulation::new(config).unwrap();
    assert!(sim.run_to_completion().is_err());
    sim.start().unwrap();
    sim.pause().unwrap();
    assert!(sim.run_ticks(3).is_err());
}

#[test]
fn metrics_count_active_npcs() {
    let mut sim = Simulation::with_defaults().unwrap();
    let mut sleeper = Entity::new("sleeper", EntityKind::Npc);
    sleeper.active = false;
    sim.world_mut().spawn(sleeper);
    assert_eq!(sim.metrics().npc_count, 0);
}

// --- Replay ---

#[test]
fn recording_can_start_in_the_middle_of_a_run() {
    let mut recorder = ReplayRecorder::new(1, 60, 1.0);
    recorder.set_initial_snapshot(World::new().snapshot(100));
    for tick in 101..=105 {
        recorder.record(tick, tick as f64 / 60.0, Vec::new(), Vec::new());
    }
    let recording = recorder.finish().unwrap();
    assert_eq!(recording.frame_at(103).unwrap().tick, 103);
    assert!(recording.frame_at(3).is_none());

    let mut player = ReplayPlayer::new(recording);
    player.seek(104).unwrap();
    assert_eq!(player.next_frame().unwrap().tick, 105);
    assert!(player.is_finished());
}

#[test]
fn frames_out_of_order_are_an_error() {
    let mut recorder = ReplayRecorder::new(1, 60, 1.0);
    recorder.set_initial_snapshot(World::new().snapshot(0));
    recorder.record(2, 0.0, Vec::new(), Vec::new());
    recorder.record(1, 0.0, Vec::new(), Vec::new());
    assert!(recorder.finish().is_err());
}

// --- NPC ---

#[test]
fn memory_without_capacity_stays_empty() {
    let mut memory = NpcMemory::new(0);
    memory.push(MemoryEntry::Acted {
        tick: 1,
        action: NpcAction::Wait,
    });
    assert!(memory.is_empty());
}

#[test]
fn script_starts_with_its_first_action() {
    let mut world = World::new();
    let id = world.spawn(Entity::new("npc", EntityKind::Npc));
    let actions = ["one", "two", "three"].map(|message| NpcAction::Speak {
        message: message.into(),
    });
    let strategy = ReasoningStrategy::Scripted {
        actions: actions.into(),
    };
    let mut npc = Npc::new(NpcConfig::new("npc"), id, strategy);
    let said: Vec<_> = (1..=4)
        .map(|tick| match npc.tick(&world, tick).unwrap() {
            NpcAction::Speak { message } => message,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(said, ["one", "two", "three", "one"]);
}

#[test]
fn first_of_equal_rules_wins() {
    let strategy: ReasoningStrategy = serde_json::from_value(serde_json::json!({
        "RuleBased": { "rules": [
            { "condition": "a", "action": "Think", "priority": 1 },
            { "condition": "b", "action": "Wait", "priority": 1 },
        ]}
    }))
    .unwrap();
    let npc = Npc::new(NpcConfig::new("npc"), EntityId::new(), strategy);
    assert!(matches!(npc.select_action(), NpcAction::Think));
}

// --- Scene ---

#[test]
fn bad_scene_spawns_nothing() {
    let mut scene = SceneDefinition::new("bad");
    scene.entities = vec![
        SceneEntity::new("fine", EntityKind::Prop),
        SceneEntity::new("broken", EntityKind::Prop).with_template("missing"),
    ];
    let mut world = World::new();
    assert!(scene.spawn_into(&mut world).is_err());
    assert_eq!(world.entity_count(), 0);
}

#[test]
fn positions_that_are_not_finite_are_rejected() {
    let toml = "name = 's'\n[[entities]]\nname = 'e'\nkind = 'Prop'\nposition = [nan, 0.0, 0.0]";
    let scene = SceneDefinition::from_toml(toml).unwrap();
    assert!(scene.spawn_into(&mut World::new()).is_err());
}

// --- Multiplayer ---

#[test]
fn player_ids_and_hosts_are_unique() {
    let mut session = Session::new("s", SessionConfig::default());
    let host = PlayerInfo::new("host").with_host(true);
    session.add_player(host.clone()).unwrap();

    let mut impostor = PlayerInfo::new("impostor");
    impostor.id = host.id;
    assert!(session.add_player(impostor).is_err());
    assert_eq!(session.get_player(host.id).unwrap().name, "host");

    let second = PlayerInfo::new("second").with_host(true);
    assert!(session.add_player(second).is_err());
}

#[test]
fn debug_output_hides_the_password() {
    let mut config = SessionConfig::default();
    config.password = "joshua1983".into();
    let session = Session::new("s", config);
    assert!(!format!("{session:?}").contains("joshua1983"));
}

// --- Features ---

#[cfg(feature = "logging")]
#[test]
fn logging_can_be_initialized_twice() {
    joshua::logging::try_init();
    joshua::logging::try_init();
}

#[cfg(feature = "npc")]
mod npc {
    use super::*;
    use bhava::mood::Emotion;
    use joshua::npc::apply_mood_contagion;

    #[test]
    fn emotions_fade() {
        let mut world = World::new();
        let id = world.spawn(Entity::new("npc", EntityKind::Npc));
        let mut npc = Npc::new(NpcConfig::new("npc"), id, ReasoningStrategy::Random)
            .with_decay_half_life(1.0)
            .unwrap();
        npc.stimulate(Emotion::Joy, 0.8, 0);
        npc.tick(&world, 600).unwrap();
        assert!(npc.mood().joy < 0.01, "joy is still {}", npc.mood().joy);
    }

    #[test]
    fn contagion_with_an_npc_that_is_gone() {
        let mut world = World::new();
        let mut npc = |name: &str, in_world: bool| {
            let entity = entity(name, EntityKind::Npc, 0.0);
            let id = entity.id;
            if in_world {
                world.spawn(entity);
            }
            Npc::new(NpcConfig::new(name), id, ReasoningStrategy::Random)
        };
        let gone = npc("gone", false);
        let mut happy = npc("happy", true);
        let mut friend = npc("friend", true);
        happy.stimulate(Emotion::Joy, 0.8, 0);
        friend.record_interaction("happy", 0.9, 0.5);

        let mut npcs = [gone, happy, friend];
        apply_mood_contagion(&mut npcs, &world);
        assert_eq!(npcs[0].mood().joy, 0.0);
        assert!(npcs[2].mood().joy > 0.0);
    }
}

#[cfg(feature = "creature")]
mod creature {
    use super::*;

    fn frightened_by_an_arrow(fear: f32) -> CreatureState {
        let mut world = World::new();
        let id = world.spawn(entity("deer", EntityKind::Npc, 0.0));
        world.spawn(entity("arrow", EntityKind::Projectile, 5.0));
        let npc = Npc::new(NpcConfig::new("deer"), id, ReasoningStrategy::Random);
        let mut state = CreatureState::new();
        state.set_drive(InstinctType::Fear, fear);
        state.tick(&npc, &world);
        state
    }

    #[test]
    fn a_threat_does_not_calm_down() {
        assert!(frightened_by_an_arrow(1.0).drive(InstinctType::Fear) > 0.99);
        assert!(frightened_by_an_arrow(0.1).drive(InstinctType::Fear) > 0.79);
    }

    #[test]
    fn any_drive_can_be_set() {
        let mut state = CreatureState::new();
        state.set_drive(InstinctType::Aggression, 0.9);
        assert!(state.drive(InstinctType::Aggression) > 0.89);
    }
}

#[cfg(feature = "navigation")]
mod navigation {
    use super::*;

    #[test]
    fn positions_left_of_the_grid_are_outside() {
        let nav = Navigator::new(10, 10, 1.0, [0.0; 3]);
        let cell = nav.world_to_grid([-0.5, 0.0, -0.5]);
        assert_eq!((cell.x, cell.y), (-1, -1));
        assert!(nav.find_path([-0.5, 0.0, 0.5], [5.0, 0.0, 5.0]).is_err());
    }

    #[test]
    fn path_ends_at_the_goal() {
        let nav = Navigator::new(10, 10, 5.0, [0.0; 3]);
        let goal = [41.0, 2.0, 43.0];
        let path = nav.find_path([1.0, 0.0, 1.0], goal).unwrap();
        assert_eq!(path.waypoints.last(), Some(&goal));
    }

    #[test]
    fn nan_is_not_a_position() {
        let nav = Navigator::new(10, 10, 1.0, [0.0; 3]);
        assert!(nav.find_path([f64::NAN; 3], [5.0; 3]).is_err());
    }
}

#[cfg(feature = "engine")]
mod engine {
    use super::*;
    use joshua::engine::EngineBridge;
    use kiran::System;
    use kiran::scene::{Tags, Transform};

    #[test]
    fn remapped_entities_leave_nothing_behind() {
        let mut map = EntityMap::new();
        let id = EntityId::new();
        let (old, new) = (kiran::Entity::new(1, 0), kiran::Entity::new(2, 0));
        map.insert(id, old);
        map.insert(id, new);
        assert_eq!(map.get_joshua(old), None);
        assert_eq!(map.get_joshua(new), Some(id));
    }

    #[test]
    fn rotation_reaches_kiran() {
        let mut turned = Entity::new("e", EntityKind::Prop);
        turned.rotation = [0.0, std::f64::consts::FRAC_PI_2, 0.0]; // yaw
        let mut bridge = KiranBridge::new();
        bridge.sync_entity(&turned, None).unwrap();
        let ke = bridge.entity_map().get_kiran(turned.id).unwrap();
        let rotation = bridge
            .kiran_world()
            .get_component::<Transform>(ke)
            .unwrap()
            .rotation;
        // A quarter turn about Y takes X to -Z.
        assert!((rotation * hisab::Vec3::X - hisab::Vec3::NEG_Z).length() < 1e-6);
    }

    #[test]
    fn unmoved_positions_keep_their_precision() {
        let mut world = World::new();
        let id = world.spawn(entity("e", EntityKind::Prop, 0.1));
        let mut bridge = KiranBridge::new();
        bridge.sync_world(&world).unwrap();
        bridge.sync_positions_to_joshua(&mut world).unwrap();
        assert_eq!(world.get(id).unwrap().position[0], 0.1);
    }

    #[test]
    fn system_syncs_both_ways() {
        let mut sim = Simulation::with_defaults().unwrap();
        let id = sim.world_mut().spawn(entity("e", EntityKind::Npc, 1.0));
        sim.start().unwrap();
        let mut kiran_world = kiran::World::new();
        JoshuaSystem::install(&mut kiran_world, sim, EntityMap::new());
        let mut system = JoshuaSystem::new();

        // Joshua's entity appears in kiran.
        system.run(&mut kiran_world);
        let ke = kiran_world
            .get_resource::<JoshuaBridgeMapResource>()
            .unwrap()
            .entity_map
            .get_kiran(id)
            .expect("no kiran entity");
        let x = |world: &kiran::World| world.get_component::<Transform>(ke).unwrap().position.x;
        assert_eq!(x(&kiran_world), 1.0);

        // Kiran moves it.
        kiran_world
            .get_component_mut::<Transform>(ke)
            .unwrap()
            .position
            .x = 2.0;
        system.run(&mut kiran_world);
        let res = kiran_world
            .get_resource_mut::<JoshuaSimulationResource>()
            .unwrap();
        assert_eq!(res.simulation.world().get(id).unwrap().position[0], 2.0);
        assert_eq!(res.simulation.tick_count(), 2);

        // Joshua moves it.
        let target = hisab::DVec3::new(3.0, 0.0, 0.0);
        res.simulation.world_mut().move_entity(id, target).unwrap();
        system.run(&mut kiran_world);
        assert_eq!(x(&kiran_world), 3.0);
    }

    #[test]
    fn scene_conversion_keeps_positions_tags_and_kinds() {
        let mut scene = SceneDefinition::new("s");
        let mut guard = SceneEntity::new("guard", EntityKind::Npc).with_position([1.0, 2.0, 3.0]);
        guard.tags.push("hostile".into());
        scene.entities.push(guard);
        let back = from_kiran_scene(&to_kiran_scene(&scene));
        assert_eq!(back.entities[0].position, [1.0, 2.0, 3.0]);
        assert!(back.entities[0].tags.contains(&"hostile".into()));
        assert_eq!(back.entities[0].kind, EntityKind::Npc);
    }

    #[test]
    fn scene_conversion_keeps_children_and_prefabs() {
        let scene = kiran::scene::load_scene(
            r#"
            name = "s"
            [[prefabs]]
            name = "tree"
            tags = ["wood"]
            [[entities]]
            name = "hill"
            position = [10.0, 0.0, 0.0]
            [[entities.children]]
            name = "oak"
            prefab = "tree"
            position = [1.0, 0.0, 0.0]
            "#,
        )
        .unwrap();
        let scene = from_kiran_scene(&scene);
        assert_eq!(scene.entities.len(), 2);
        assert_eq!(scene.entities[1].name, "oak");
        assert_eq!(scene.entities[1].position, [11.0, 0.0, 0.0]);
        assert_eq!(scene.entities[1].template.as_deref(), Some("tree"));
    }

    #[test]
    fn tags_reach_kiran_without_the_component() {
        let mut tagged = Entity::new("e", EntityKind::Prop);
        tagged.tags.push("red".into());
        let mut bridge = KiranBridge::new();
        bridge.sync_entity(&tagged, None).unwrap();
        let ke = bridge.entity_map().get_kiran(tagged.id).unwrap();
        bridge.kiran_world_mut().remove_component::<Tags>(ke);
        bridge.sync_entity(&tagged, None).unwrap();
        let tags = bridge.kiran_world().get_component::<Tags>(ke).unwrap();
        assert_eq!(tags.0, ["red"]);
    }
}
