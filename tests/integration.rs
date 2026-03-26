#[test]
fn error_types_accessible() {
    let e = joshua::error::JoshuaError::InvalidParameter("test".into());
    assert!(e.to_string().contains("test"));
}

#[test]
fn simulation_config_defaults() {
    let cfg = joshua::simulation::SimulationConfig::new();
    assert_eq!(cfg.tick_rate_hz, 60);
    assert!(!cfg.headless);
}

#[test]
fn npc_id_roundtrip() {
    let id = joshua::npc::NpcId::new();
    let json = serde_json::to_string(&id).unwrap();
    let back: joshua::npc::NpcId = serde_json::from_str(&json).unwrap();
    assert_eq!(id, back);
}

#[test]
fn simulation_full_lifecycle() {
    use joshua::*;
    let cfg = SimulationConfig::new()
        .with_max_ticks(Some(10))
        .with_headless(true);
    let mut sim = Simulation::new(cfg).unwrap();
    sim.world_mut().spawn(Entity::new("npc", EntityKind::Npc));
    sim.start().unwrap();
    let results = sim.run_to_completion().unwrap();
    assert_eq!(results.len(), 10);
    assert_eq!(sim.state(), SimulationState::Complete);
}

#[test]
fn world_spawn_query_snapshot() {
    use joshua::*;
    let mut world = World::new();

    let mut e = Entity::new("close", EntityKind::Npc);
    e.position = [1.0, 0.0, 0.0];
    world.spawn(e);

    let mut e = Entity::new("far", EntityKind::Prop);
    e.position = [100.0, 0.0, 0.0];
    world.spawn(e);

    let nearby = world.query_radius(hisab::DVec3::ZERO, 5.0);
    assert_eq!(nearby.len(), 1);

    let snap = world.snapshot(1);
    assert_eq!(snap.entities.len(), 2);
}

#[test]
fn replay_record_and_playback() {
    use joshua::*;

    let mut world = World::new();
    world.spawn(Entity::new("e", EntityKind::Npc));

    let mut recorder = ReplayRecorder::new(42, 60, 1.0);
    recorder.set_initial_snapshot(world.snapshot(0));
    for tick in 1..=5 {
        recorder.record(tick, tick as f64 / 60.0, Vec::new(), Vec::new());
    }
    let recording = recorder.finish().unwrap();

    let mut player = ReplayPlayer::new(recording);
    assert!(player.verify_seed(42));
    assert_eq!(player.total_frames(), 5);

    let mut count = 0;
    while player.next_frame().is_some() {
        count += 1;
    }
    assert_eq!(count, 5);
    assert!(player.is_finished());
}

#[test]
fn scene_load_and_spawn() {
    use joshua::*;

    let toml_str = r#"
name = "Integration Test"

[[entities]]
name = "chair"
kind = "Prop"
position = [1.0, 0.0, 0.0]
"#;

    let scene = SceneDefinition::from_toml(toml_str).unwrap();
    let mut world = World::new();
    let results = scene.spawn_into(&mut world).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(world.entity_count(), 1);
}

#[test]
fn npc_perceive_and_tick() {
    use joshua::*;

    let mut world = World::new();
    let mut npc_entity = Entity::new("guard", EntityKind::Npc);
    npc_entity.position = [0.0; 3];
    let npc_eid = npc_entity.id;
    world.spawn(npc_entity);

    let mut target = Entity::new("target", EntityKind::Prop);
    target.position = [5.0, 0.0, 0.0];
    world.spawn(target);

    let cfg = NpcConfig::new("guard")
        .with_perception_radius(50.0)
        .with_memory_capacity(100);
    let mut npc = Npc::new(cfg, npc_eid, ReasoningStrategy::Random);
    let action = npc.tick(&world, 1).unwrap();
    assert!(matches!(action, NpcAction::Wait));
    assert_eq!(npc.memory.len(), 2); // perception + action
}

#[test]
fn multiplayer_session() {
    use joshua::multiplayer::*;

    let mut session = Session::new("test", SessionConfig::default());
    let player = PlayerInfo::new("Alice").with_host(true);
    session.add_player(player).unwrap();
    assert_eq!(session.player_count(), 1);
    assert!(session.host().is_some());
}

#[test]
fn script_registry() {
    use joshua::script::*;

    let mut reg = ScriptRegistry::new();
    let cfg = ScriptConfig::wasm("brain", "brain.wasm");
    let id = cfg.id;
    reg.register(cfg);
    assert_eq!(reg.count(), 1);
    assert!(reg.find_by_name("brain").is_some());
    reg.unregister(id);
    assert_eq!(reg.count(), 0);
}

#[test]
fn editor_undo_redo() {
    use joshua::editor::*;
    use joshua::world::EntityId;

    let mut state = EditorState::new();
    state.execute(EditorCommand::Select {
        entity_id: EntityId::new(),
    });
    assert!(state.can_undo());
    state.undo();
    assert!(state.can_redo());
    state.redo();
    assert!(state.can_undo());
}
