//! All integrations in one simulation: a sandboxed script decides for an NPC, impetus moves
//! what it kicks, libro keeps the record, and tarang films it.
#![cfg(all(
    feature = "audit",
    feature = "media",
    feature = "physics",
    feature = "sandbox",
    target_os = "linux"
))]

use std::io::Cursor;

use joshua::audit::AuditTrail;
use joshua::media::{VideoOptions, VideoReader, VideoRecorder};
use joshua::*;
use serde_json::json;

/// Kicks the ball in tick 3.
const SCRIPT: &str = r#"
case "$JOSHUA_EVENT" in
    *'"tick":3}'*) echo '{"kind": "action", "payload": {"Interact": {"target": "ball"}}}' ;;
    *) echo '{"kind": "action", "payload": "Wait"}' ;;
esac
"#;

struct Outcome {
    recording: Recording,
    video: Vec<u8>,
    ball: [f64; 3],
}

fn play(runner: &mut ScriptRunner) -> Outcome {
    let mut sim = Simulation::new(SimulationConfig::new().with_seed(1983)).unwrap();
    let mut physics = ImpetusBridge::new(&PhysicsConfig::default(), sim.config().dt()).unwrap();
    let mut add = |sim: &mut Simulation, name: &str, kind, position, body| {
        let mut entity = Entity::new(name, kind);
        entity.id = sim.next_entity_id();
        entity.position = position;
        let (body_type, shape) = body;
        physics
            .add_body(&RigidBodyDesc::for_entity(&entity, body_type, shape))
            .unwrap();
        sim.spawn(entity)
    };
    let floor = ColliderShape::Box {
        half_extents: [40.0, 1.0, 40.0],
    };
    let ground = (BodyType::Static, floor);
    add(
        &mut sim,
        "floor",
        EntityKind::Prop,
        [0.0, -1.0, 0.0],
        ground,
    );
    let round = (BodyType::Dynamic, ColliderShape::Sphere { radius: 0.5 });
    let ball = add(&mut sim, "ball", EntityKind::Prop, [0.0, 2.0, 0.0], round);
    let person = ColliderShape::Capsule {
        radius: 0.4,
        half_height: 0.6,
    };
    let person = (BodyType::Kinematic, person);
    let player = add(
        &mut sim,
        "striker",
        EntityKind::Npc,
        [-3.0, 1.0, 0.0],
        person,
    );
    let mut npc = Npc::new(NpcConfig::new("striker"), player, ReasoningStrategy::Random);
    npc.config.id = NpcId::from_seed(sim.seed(), 0);

    let mut scripts = ScriptRegistry::new();
    let sh = ScriptLanguage::Custom("sh".into());
    let script = scripts.register(ScriptConfig::new("striker", "striker.sh", sh));

    let options = {
        let mut options = VideoOptions::default();
        (options.width, options.height, options.fps) = (320, 180, 60);
        options.view_width = 30.0;
        options
    };
    let mut video = VideoRecorder::new(Cursor::new(Vec::new()), options).unwrap();
    let mut recorder = ReplayRecorder::new(sim.seed(), 60, 1.0);
    recorder.set_initial_snapshot(sim.world().snapshot(0));
    sim.start().unwrap();

    for tick in 1..=60 {
        let mut inputs = vec![];
        if tick <= 5 {
            let call = ScriptCall::new("tick", json!({ "tick": tick }));
            for event in runner.call(&mut scripts, script, &call).unwrap() {
                if let Some(action) = event.npc_action() {
                    let action = action.unwrap();
                    let payload = serde_json::to_value(&action).unwrap();
                    inputs.push(InputEntry::new(tick, "script", payload));
                    npc.decide(action);
                }
            }
        }
        let action = npc.tick(sim.world(), tick).unwrap();
        if matches!(&action, NpcAction::Interact { target } if target == "ball") {
            physics.apply_impulse(ball, [5.0, 0.0, 0.0]).unwrap();
        }
        let npc_id = npc.config.id;
        sim.emit(TickEvent::NpcAction { npc_id, action });
        sim.step_physics(&mut physics).unwrap();
        recorder.record_frame(FrameRecord::new(sim.step().unwrap(), inputs));
        video.add_frame(sim.world()).unwrap();
    }
    Outcome {
        recording: recorder.finish().unwrap(),
        video: video.finish().unwrap().into_inner(),
        ball: sim.world().get(ball).unwrap().position,
    }
}

#[test]
fn everything_works_together_and_is_reproducible() {
    let dir = std::env::temp_dir().join(format!("joshua-everything-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("striker.sh"), SCRIPT).unwrap();
    let sh = ScriptLanguage::Custom("sh".into());
    let runner = ScriptRunner::new(&dir).and_then(|r| r.with_interpreter(sh, "sh", &[]));
    let mut runner = match runner {
        Ok(runner) => runner,
        Err(e) => {
            eprintln!("skipped: {e}");
            return;
        }
    };
    let first = play(&mut runner);
    let second = play(&mut runner);
    std::fs::remove_dir_all(&dir).unwrap();

    // The ball was kicked, and has come down on the floor.
    assert!(first.ball[0] > 3.0, "{:?}", first.ball);
    assert!((first.ball[1] - 0.5).abs() < 0.3, "{:?}", first.ball);
    let collisions = first.recording.frames.iter().flat_map(|f| &f.events);
    let collisions = collisions.filter(|e| matches!(e, TickEvent::Physics { .. }));
    assert!(collisions.count() > 0);

    // The trail of one run fits the other, and notices the smallest change.
    let trail = AuditTrail::of_recording(&first.recording).unwrap();
    trail.verify_recording(&second.recording).unwrap();
    assert_eq!(first.ball, second.ball);
    assert!(first.video == second.video);
    let mut changed = second.recording.clone();
    changed.frames[2].inputs.clear();
    let error = trail.verify_recording(&changed).unwrap_err().to_string();
    assert!(
        error.contains("from tick 3") || error.contains("tick 3"),
        "{error}"
    );

    let mut video = VideoReader::new(Cursor::new(first.video)).unwrap();
    let mut frames = 0;
    while video.next_frame().unwrap().is_some() {
        frames += 1;
    }
    assert_eq!(frames, 60);
}
