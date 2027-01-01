//! "Same seed + same inputs = same outputs", checked on the bytes.

use joshua::*;

const SCENE: &str = r#"
name = "Yard"
seed = 1983

[[templates]]
name = "guard"
kind = "Npc"
tags = ["guard"]
properties = { armor = 3, speed = 1.5, shift = "night", rank = "sergeant" }

[templates.npc]
personality_prompt = "You are a guard."
perception_radius = 30.0

[templates.npc.strategy.Scripted]
actions = ["Wait", { Move = { x = 1.0, y = 0.0, z = 2.0 } }, "Think"]

[[entities]]
name = "alice"
kind = "Npc"
template = "guard"

[[entities]]
name = "bob"
kind = "Npc"
template = "guard"
position = [3.0, 0.0, 4.0]

[[entities]]
name = "crate"
kind = "Prop"
position = [5.0, 0.0, 0.0]
"#;

/// Everything there is about a run.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Run {
    sim: Simulation,
    npcs: Vec<Npc>,
    recorder: ReplayRecorder,
}

impl Run {
    fn new() -> Self {
        let scene = SceneDefinition::from_toml(SCENE).unwrap();
        let config = SimulationConfig::new().with_tick_rate_hz(30);
        let mut sim = Simulation::new(config).unwrap();
        let npcs = sim.load_scene(&scene).unwrap();
        let mut recorder = ReplayRecorder::new(sim.seed(), 30, 1.0);
        recorder.set_initial_snapshot(sim.world().snapshot(0));
        sim.start().unwrap();
        Self {
            sim,
            npcs,
            recorder,
        }
    }

    /// A game that uses everything: random movement, spawning, despawning and NPCs.
    fn play(&mut self, ticks: u64) {
        for _ in 0..ticks {
            let tick = self.sim.tick_count() + 1;
            if tick.is_multiple_of(3) {
                let mut arrow = Entity::new(format!("arrow_{tick}"), EntityKind::Projectile);
                arrow.id = self.sim.next_entity_id();
                arrow.position = std::array::from_fn(|_| self.sim.rand_range(-9.0, 9.0));
                self.sim.spawn(arrow);
            }
            if tick.is_multiple_of(5) {
                let oldest = self.sim.world().query_kind(&EntityKind::Projectile)[0].id;
                self.sim.despawn(oldest);
            }
            for npc in &mut self.npcs {
                let action = npc.tick(self.sim.world(), tick).unwrap();
                self.sim.emit(TickEvent::NpcAction {
                    npc_id: npc.config.id,
                    action,
                });
            }
            #[cfg(feature = "npc")]
            joshua::npc::apply_mood_contagion(&mut self.npcs, self.sim.world());

            let result = self.sim.step().unwrap();
            self.recorder.record_frame(FrameRecord::new(result, vec![]));
        }
    }

    fn save(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

/// Compare the saved bytes. Shows only where they first differ: they are long.
#[track_caller]
fn assert_same(a: &Run, b: &Run) {
    let (a, b) = (a.save(), b.save());
    if let Some(i) = a.bytes().zip(b.bytes()).position(|(x, y)| x != y) {
        let around = |s: &str| {
            let bytes = &s.as_bytes()[i.saturating_sub(80)..(i + 40).min(s.len())];
            String::from_utf8_lossy(bytes).into_owned()
        };
        panic!("difference at byte {i}:\n{}\n{}", around(&a), around(&b));
    }
    assert_eq!(a.len(), b.len());
}

#[test]
fn two_runs_are_identical() {
    let mut a = Run::new();
    let mut b = Run::new();
    assert_same(&a, &b);
    a.play(100);
    b.play(100);
    assert_same(&a, &b);
}

#[test]
fn saving_and_loading_makes_no_difference() {
    let mut original = Run::new();
    original.play(50);
    let mut loaded: Run = serde_json::from_str(&original.save()).unwrap();
    assert_same(&loaded, &original);
    original.play(50);
    loaded.play(50);
    assert_same(&loaded, &original);
}

#[test]
fn recording_of_a_run_plays_back() {
    let mut run = Run::new();
    run.play(20);
    let recording = run.recorder.finish().unwrap();
    let json = serde_json::to_string(&recording).unwrap();
    let mut player = ReplayPlayer::new(serde_json::from_str(&json).unwrap());
    assert_eq!(player.initial_snapshot().entities.len(), 3);

    let first = player.next_frame().unwrap();
    // The three entities of the scene, and what the two NPCs did.
    assert_eq!(first.events.len(), 5);
    while player.next_frame().is_some() {}
    assert_eq!(player.current_tick(), 20);
}
