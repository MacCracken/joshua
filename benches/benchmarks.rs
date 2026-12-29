use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use joshua::*;

fn bench_world_spawn(c: &mut Criterion) {
    c.bench_function("world_spawn_100", |b| {
        b.iter(|| {
            let mut world = World::new();
            for i in 0..100 {
                world.spawn(Entity::new(format!("entity_{i}"), EntityKind::Npc));
            }
        });
    });
}

fn bench_world_query_radius(c: &mut Criterion) {
    let mut world = World::new();
    for i in 0..1000 {
        let mut e = Entity::new(format!("e_{i}"), EntityKind::Npc);
        e.position = [(i % 100) as f64, ((i / 100) % 10) as f64, 0.0];
        world.spawn(e);
    }
    c.bench_function("world_query_radius_1000", |b| {
        b.iter(|| {
            black_box(world.query_radius(hisab::DVec3::new(50.0, 5.0, 0.0), 10.0));
        });
    });
}

/// Many entities, few of them in range: what the spatial index is for.
fn bench_large_world(c: &mut Criterion) {
    let mut world = World::new();
    for i in 0..10_000 {
        let mut e = Entity::new(format!("e_{i}"), EntityKind::Npc);
        e.position = [(i % 100) as f64, (i / 100) as f64, 0.0];
        world.spawn(e);
    }
    let center = hisab::DVec3::new(50.0, 50.0, 0.0);
    c.bench_function("world_query_radius_10000", |b| {
        b.iter(|| black_box(world.query_radius(center, 5.0)));
    });
    c.bench_function("world_rebuild_index_10000", |b| {
        b.iter(|| world.rebuild_spatial_index());
    });
    world.rebuild_spatial_index();
    c.bench_function("world_query_radius_indexed_10000", |b| {
        b.iter(|| black_box(world.query_radius_indexed(center, 5.0)));
    });
}

fn bench_world_despawn(c: &mut Criterion) {
    let mut world = World::new();
    let ids: Vec<_> = (0..1000)
        .map(|i| world.spawn(Entity::new(format!("e_{i}"), EntityKind::Prop)))
        .collect();
    c.bench_function("world_despawn_1000", |b| {
        b.iter_batched(
            || world.clone(),
            |mut world| {
                for id in &ids {
                    black_box(world.despawn(*id));
                }
            },
            BatchSize::LargeInput,
        );
    });
}

fn bench_world_query_radius_indexed(c: &mut Criterion) {
    let mut world = World::new();
    for i in 0..1000 {
        let mut e = Entity::new(format!("e_{i}"), EntityKind::Npc);
        e.position = [(i % 100) as f64, ((i / 100) % 10) as f64, 0.0];
        world.spawn(e);
    }
    world.rebuild_spatial_index();
    c.bench_function("world_query_radius_indexed_1000", |b| {
        b.iter(|| {
            black_box(world.query_radius_indexed(hisab::DVec3::new(50.0, 5.0, 0.0), 10.0));
        });
    });
}

fn bench_simulation_step(c: &mut Criterion) {
    c.bench_function("simulation_step", |b| {
        let cfg = SimulationConfig::new();
        let mut sim = Simulation::new(cfg).unwrap();
        sim.start().unwrap();
        b.iter(|| {
            sim.step().unwrap();
        });
    });
}

fn bench_simulation_100_ticks(c: &mut Criterion) {
    c.bench_function("simulation_100_ticks", |b| {
        b.iter(|| {
            let cfg = SimulationConfig::new().with_max_ticks(Some(100));
            let mut sim = Simulation::new(cfg).unwrap();
            sim.start().unwrap();
            sim.run_to_completion().unwrap();
        });
    });
}

fn bench_npc_tick(c: &mut Criterion) {
    let mut world = World::new();
    let mut npc_entity = Entity::new("npc", EntityKind::Npc);
    npc_entity.position = [0.0; 3];
    let npc_eid = npc_entity.id;
    world.spawn(npc_entity);

    for i in 0..50 {
        let mut e = Entity::new(format!("target_{i}"), EntityKind::Prop);
        e.position = [(i as f64) * 2.0, 0.0, 0.0];
        world.spawn(e);
    }

    let cfg = NpcConfig::new("npc")
        .with_perception_radius(50.0)
        .with_memory_capacity(100);
    let mut npc = Npc::new(cfg, npc_eid, ReasoningStrategy::Random);

    c.bench_function("npc_tick", |b| {
        b.iter(|| {
            npc.tick(&world, npc.ticks_alive + 1).unwrap();
        });
    });
}

/// 100 NPCs that see each other and walk to and fro.
fn bench_tick_npcs(c: &mut Criterion) {
    let mut sim = Simulation::with_defaults().unwrap();
    let mut npcs: Vec<_> = (0..100)
        .map(|i| {
            let mut e = Entity::new(format!("npc_{i}"), EntityKind::Npc);
            e.position = [(i % 10) as f64 * 5.0, 0.0, (i / 10) as f64 * 5.0];
            let [x, y, z] = e.position;
            let actions = [z, z + 20.0].map(|z| NpcAction::Move { x, y, z });
            let strategy = ReasoningStrategy::Scripted {
                actions: actions.into(),
            };
            let config = NpcConfig::new("npc").with_perception_radius(15.0);
            Npc::new(config, sim.world_mut().spawn(e), strategy)
        })
        .collect();
    sim.start().unwrap();
    c.bench_function("tick_100_npcs", |b| {
        b.iter(|| {
            sim.tick_npcs(&mut npcs).unwrap();
            sim.step().unwrap()
        });
    });
}

fn bench_editor(c: &mut Criterion) {
    let mut scene = SceneDefinition::new("bench");
    for i in 0..1000 {
        let entity = SceneEntity::new(format!("e_{i}"), EntityKind::Prop);
        scene.entities.push(entity);
    }
    let mut editor = SceneEditor::open(&scene).unwrap();
    let entity_id = editor.world().entities().nth(500).unwrap().id;
    c.bench_function("editor_delete_undo_1000", |b| {
        b.iter(|| {
            editor
                .run(EditorCommand::DeleteEntity { entity_id })
                .unwrap();
            black_box(editor.undo());
        });
    });
}

fn bench_world_snapshot(c: &mut Criterion) {
    let mut world = World::new();
    for i in 0..500 {
        let mut e = Entity::new(format!("e_{i}"), EntityKind::Prop);
        e.position = [i as f64, 0.0, 0.0];
        world.spawn(e);
    }
    c.bench_function("world_snapshot_500", |b| {
        b.iter(|| {
            black_box(world.snapshot(1));
        });
    });
}

fn bench_replay_record(c: &mut Criterion) {
    c.bench_function("replay_record_100_frames", |b| {
        b.iter(|| {
            let mut world = World::new();
            world.spawn(Entity::new("e", EntityKind::Npc));
            let mut recorder = ReplayRecorder::new(42, 60, 1.0);
            recorder.set_initial_snapshot(world.snapshot(0));
            for tick in 1..=100 {
                recorder.record(tick, tick as f64 / 60.0, Vec::new(), Vec::new());
            }
            recorder.finish().unwrap();
        });
    });
}

fn bench_scene_spawn(c: &mut Criterion) {
    let mut scene = SceneDefinition::new("bench");
    for i in 0..100 {
        scene.entities.push(
            SceneEntity::new(format!("e_{i}"), EntityKind::Prop)
                .with_position([i as f64, 0.0, 0.0]),
        );
    }

    c.bench_function("scene_spawn_100", |b| {
        b.iter(|| {
            let mut world = World::new();
            scene.spawn_into(&mut world).unwrap();
        });
    });
}

criterion_group!(
    benches,
    bench_world_spawn,
    bench_world_query_radius,
    bench_world_query_radius_indexed,
    bench_large_world,
    bench_world_despawn,
    bench_simulation_step,
    bench_simulation_100_ticks,
    bench_npc_tick,
    bench_tick_npcs,
    bench_editor,
    bench_world_snapshot,
    bench_replay_record,
    bench_scene_spawn,
);
criterion_main!(benches);
