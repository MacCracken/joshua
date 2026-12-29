//! Benchmarks of the integrations with other crates.

use std::hint::black_box;
use std::io::Cursor;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use joshua::audit::AuditTrail;
use joshua::media::{VideoOptions, VideoRecorder};
use joshua::*;

fn bench_physics(c: &mut Criterion) {
    let mut physics = ImpetusBridge::new(&PhysicsConfig::default(), 1.0 / 60.0).unwrap();
    let mut world = World::new();
    let mut add = |body_type, shape, position| {
        let mut entity = Entity::new("body", EntityKind::Prop);
        entity.position = position;
        physics
            .add_body(&RigidBodyDesc::for_entity(&entity, body_type, shape))
            .unwrap();
        world.spawn(entity);
    };
    let floor = ColliderShape::Box {
        half_extents: [100.0, 1.0, 100.0],
    };
    add(BodyType::Static, floor, [0.0, -1.0, 0.0]);
    for i in 0..100 {
        let position = [(i % 10) as f64 * 1.5, 0.5, (i / 10) as f64 * 1.5];
        add(
            BodyType::Dynamic,
            ColliderShape::Sphere { radius: 0.5 },
            position,
        );
    }
    let ids: Vec<_> = world.entities().skip(1).map(|e| e.id).collect();
    c.bench_function("physics_step_100_bodies", |b| {
        b.iter(|| {
            // Bodies that come to rest cost nothing.
            for id in &ids {
                physics.apply_impulse(*id, [0.0, 0.01, 0.0]).unwrap();
            }
            physics.sync_from_world(&world).unwrap();
            black_box(physics.step(1.0 / 60.0).unwrap());
            physics.sync_to_world(&mut world).unwrap();
        });
    });
}

fn bench_audit(c: &mut Criterion) {
    let mut sim = Simulation::with_defaults().unwrap();
    let snapshot = sim.world().snapshot(0);
    sim.start().unwrap();
    let frames: Vec<_> = (0..1000)
        .map(|i| {
            if i % 10 == 0 {
                sim.emit(TickEvent::Custom {
                    kind: "event".into(),
                    payload: i.into(),
                });
            }
            FrameRecord::new(sim.step().unwrap(), vec![])
        })
        .collect();
    c.bench_function("audit_1000_frames", |b| {
        b.iter_batched(
            || AuditTrail::start(sim.config(), &snapshot).unwrap(),
            |mut trail| {
                for frame in &frames {
                    trail.record_frame(frame).unwrap();
                }
                trail
            },
            BatchSize::SmallInput,
        );
    });
}

fn bench_video(c: &mut Criterion) {
    let mut world = World::new();
    for i in 0..200 {
        let mut entity = Entity::new("e", EntityKind::Npc);
        entity.position = [
            (i % 20) as f64 * 4.0 - 40.0,
            0.0,
            (i / 20) as f64 * 4.0 - 20.0,
        ];
        world.spawn(entity);
    }
    let file = Cursor::new(Vec::new());
    let mut recorder = VideoRecorder::new(file, VideoOptions::default()).unwrap();
    c.bench_function("video_frame_720p", |b| {
        b.iter(|| {
            for entity in world.entities_mut() {
                entity.position[0] += 0.01;
            }
            recorder.add_frame(&world).unwrap();
        });
    });
}

fn bench_script(c: &mut Criterion) {
    let dir = std::env::temp_dir().join(format!("joshua-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("nop.sh"), "exit 0").unwrap();
    let sh = ScriptLanguage::Custom("sh".into());
    let runner = ScriptRunner::new(&dir).and_then(|r| r.with_interpreter(sh.clone(), "sh", &[]));
    match runner {
        Ok(mut runner) => {
            let mut scripts = ScriptRegistry::new();
            let id = scripts.register(ScriptConfig::new("nop", "nop.sh", sh));
            let call = ScriptCall::new("tick", serde_json::Value::Null);
            c.bench_function("script_call", |b| {
                b.iter(|| runner.call(&mut scripts, id, &call).unwrap());
            });
        }
        Err(e) => eprintln!("script_call is skipped: {e}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

criterion_group!(
    benches,
    bench_physics,
    bench_audit,
    bench_video,
    bench_script
);
criterion_main!(benches);
