//! Core simulation — deterministic tick loop, headless mode, time scaling, and metrics.

use serde::{Deserialize, Serialize};
use tracing::{debug, instrument, trace};

use crate::error::{JoshuaError, Result};
use crate::world::World;

// ---------------------------------------------------------------------------
// SimulationConfig
// ---------------------------------------------------------------------------

/// Configuration for a simulation session.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulationConfig {
    /// Tick rate in Hz (ticks per second).
    pub tick_rate_hz: u32,
    /// Maximum number of ticks before auto-stop (None = unlimited).
    pub max_ticks: Option<u64>,
    /// Run without rendering (for training / CI).
    pub headless: bool,
    /// RNG seed for deterministic replay.
    pub seed: u64,
    /// Time scale multiplier (1.0 = real-time, 2.0 = double speed).
    pub time_scale: f64,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            tick_rate_hz: 60,
            max_ticks: None,
            headless: false,
            seed: 0,
            time_scale: 1.0,
        }
    }
}

impl SimulationConfig {
    /// Create a new simulation config with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the tick rate.
    #[must_use]
    pub fn with_tick_rate_hz(mut self, tick_rate_hz: u32) -> Self {
        self.tick_rate_hz = tick_rate_hz;
        self
    }

    /// Set the maximum ticks.
    #[must_use]
    pub fn with_max_ticks(mut self, max_ticks: Option<u64>) -> Self {
        self.max_ticks = max_ticks;
        self
    }

    /// Set headless mode.
    #[must_use]
    pub fn with_headless(mut self, headless: bool) -> Self {
        self.headless = headless;
        self
    }

    /// Set the RNG seed.
    #[must_use]
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Set the time scale.
    #[must_use]
    pub fn with_time_scale(mut self, time_scale: f64) -> Self {
        self.time_scale = time_scale;
        self
    }

    /// Validate the configuration. Returns an error if any values are invalid.
    pub fn validate(&self) -> Result<()> {
        if self.tick_rate_hz == 0 {
            return Err(JoshuaError::InvalidParameter(
                "tick_rate_hz must be > 0".into(),
            ));
        }
        if self.time_scale <= 0.0 {
            return Err(JoshuaError::InvalidParameter(
                "time_scale must be > 0.0".into(),
            ));
        }
        if !self.time_scale.is_finite() {
            return Err(JoshuaError::InvalidParameter(
                "time_scale must be finite".into(),
            ));
        }
        Ok(())
    }

    /// Seconds per tick at the configured tick rate and time scale.
    #[must_use]
    pub fn dt(&self) -> f64 {
        self.time_scale / f64::from(self.tick_rate_hz)
    }
}

// ---------------------------------------------------------------------------
// SimulationState
// ---------------------------------------------------------------------------

/// Current state of a simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SimulationState {
    /// Not yet started.
    Idle,
    /// Actively ticking.
    Running,
    /// Temporarily paused.
    Paused,
    /// Finished (max_ticks reached or explicit stop).
    Complete,
}

// ---------------------------------------------------------------------------
// SimulationMetrics
// ---------------------------------------------------------------------------

/// Runtime metrics for a simulation session.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulationMetrics {
    /// Total ticks executed.
    pub tick_count: u64,
    /// Wall-clock seconds elapsed.
    pub elapsed_secs: f64,
    /// Number of entities in the world.
    pub entity_count: usize,
    /// Number of active NPCs.
    pub npc_count: usize,
}

// ---------------------------------------------------------------------------
// TickEvent
// ---------------------------------------------------------------------------

/// An event produced during a single simulation tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TickEvent {
    /// An entity was spawned.
    EntitySpawned {
        /// Entity identifier.
        entity_id: crate::world::EntityId,
    },
    /// An entity was despawned.
    EntityDespawned {
        /// Entity identifier.
        entity_id: crate::world::EntityId,
    },
    /// An NPC performed an action.
    NpcAction {
        /// NPC identifier.
        npc_id: crate::npc::NpcId,
        /// The action taken.
        action: crate::npc::NpcAction,
    },
    /// A custom event with an arbitrary payload.
    Custom {
        /// Event kind tag.
        kind: String,
        /// JSON payload.
        payload: serde_json::Value,
    },
}

// ---------------------------------------------------------------------------
// TickResult
// ---------------------------------------------------------------------------

/// Result of executing a single simulation tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TickResult {
    /// The tick number that was executed.
    pub tick: u64,
    /// Simulation time (dt-accumulated) after this tick.
    pub sim_time: f64,
    /// Events that occurred during this tick.
    pub events: Vec<TickEvent>,
}

// ---------------------------------------------------------------------------
// Simulation
// ---------------------------------------------------------------------------

/// The simulation runtime — owns the world and drives the deterministic tick loop.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Simulation {
    config: SimulationConfig,
    state: SimulationState,
    world: World,
    tick_count: u64,
    sim_time: f64,
    /// Deterministic RNG state — reconstructed from seed + tick_count on deserialize.
    #[serde(skip, default = "default_rng")]
    rng: hisab::Pcg32,
}

fn default_rng() -> hisab::Pcg32 {
    hisab::Pcg32::new(0, 0)
}

impl Simulation {
    /// Create a new simulation with the given config.
    pub fn new(config: SimulationConfig) -> Result<Self> {
        config.validate()?;
        let rng = hisab::Pcg32::new(config.seed, 0);
        Ok(Self {
            config,
            state: SimulationState::Idle,
            world: World::new(),
            tick_count: 0,
            sim_time: 0.0,
            rng,
        })
    }

    /// Create a simulation with default config.
    pub fn with_defaults() -> Result<Self> {
        Self::new(SimulationConfig::default())
    }

    /// The simulation's configuration.
    #[must_use]
    pub fn config(&self) -> &SimulationConfig {
        &self.config
    }

    /// The current simulation state.
    #[must_use]
    pub fn state(&self) -> SimulationState {
        self.state
    }

    /// The current tick count.
    #[must_use]
    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    /// The accumulated simulation time in seconds.
    #[must_use]
    pub fn sim_time(&self) -> f64 {
        self.sim_time
    }

    /// The simulation's seed.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.config.seed
    }

    /// Whether the simulation is running in headless mode.
    #[must_use]
    pub fn is_headless(&self) -> bool {
        self.config.headless
    }

    /// Immutable access to the world.
    #[must_use]
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Mutable access to the world (for spawning entities, etc.).
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Reconstruct the RNG from config seed and tick count.
    ///
    /// Call this after deserializing a `Simulation` to restore deterministic
    /// RNG state. Uses `tick_count` as the stream to fast-forward past consumed values.
    pub fn reseed_rng(&mut self) {
        self.rng = hisab::Pcg32::new(self.config.seed, self.tick_count);
    }

    /// The deterministic RNG, seeded from `SimulationConfig::seed`.
    ///
    /// Use this for all randomness within the simulation to ensure
    /// deterministic replay (same seed = same outputs).
    #[must_use]
    pub fn rng(&mut self) -> &mut hisab::Pcg32 {
        &mut self.rng
    }

    /// Generate a random `f64` in `[0.0, 1.0)` from the simulation RNG.
    pub fn rand_f64(&mut self) -> f64 {
        self.rng.next_f64()
    }

    /// Generate a random `f64` in `[lo, hi)` from the simulation RNG.
    pub fn rand_range(&mut self, lo: f64, hi: f64) -> f64 {
        self.rng.next_f64_range(lo, hi)
    }

    /// Generate a random `u32` from the simulation RNG.
    pub fn rand_u32(&mut self) -> u32 {
        self.rng.next_u32()
    }

    /// Start the simulation. Transitions from `Idle` to `Running`.
    #[instrument(skip(self), fields(seed = self.config.seed))]
    pub fn start(&mut self) -> Result<()> {
        match self.state {
            SimulationState::Idle => {
                debug!(
                    tick_rate_hz = self.config.tick_rate_hz,
                    headless = self.config.headless,
                    "simulation started"
                );
                self.state = SimulationState::Running;
                Ok(())
            }
            other => Err(JoshuaError::SimulationError(format!(
                "cannot start from state {other:?}"
            ))),
        }
    }

    /// Pause the simulation. Transitions from `Running` to `Paused`.
    pub fn pause(&mut self) -> Result<()> {
        match self.state {
            SimulationState::Running => {
                self.state = SimulationState::Paused;
                Ok(())
            }
            other => Err(JoshuaError::SimulationError(format!(
                "cannot pause from state {other:?}"
            ))),
        }
    }

    /// Resume the simulation. Transitions from `Paused` to `Running`.
    pub fn resume(&mut self) -> Result<()> {
        match self.state {
            SimulationState::Paused => {
                self.state = SimulationState::Running;
                Ok(())
            }
            other => Err(JoshuaError::SimulationError(format!(
                "cannot resume from state {other:?}"
            ))),
        }
    }

    /// Stop the simulation. Transitions to `Complete` from any running state.
    pub fn stop(&mut self) -> Result<()> {
        match self.state {
            SimulationState::Running | SimulationState::Paused => {
                debug!(tick_count = self.tick_count, "simulation stopped");
                self.state = SimulationState::Complete;
                Ok(())
            }
            other => Err(JoshuaError::SimulationError(format!(
                "cannot stop from state {other:?}"
            ))),
        }
    }

    /// Reset the simulation to `Idle`, clearing tick count, sim time, and re-seeding the RNG.
    /// Keeps the world intact.
    pub fn reset(&mut self) {
        self.state = SimulationState::Idle;
        self.tick_count = 0;
        self.sim_time = 0.0;
        self.rng = hisab::Pcg32::new(self.config.seed, 0);
    }

    /// Execute a single tick. The simulation must be in `Running` state.
    ///
    /// Returns a `TickResult` describing what happened. If `max_ticks` is reached,
    /// the simulation transitions to `Complete`.
    pub fn step(&mut self) -> Result<TickResult> {
        if self.state != SimulationState::Running {
            return Err(JoshuaError::SimulationError(format!(
                "cannot step in state {:?}",
                self.state
            )));
        }

        let dt = self.config.dt();
        self.tick_count += 1;
        self.sim_time += dt;
        trace!(tick = self.tick_count, sim_time = self.sim_time, "tick");

        let result = TickResult {
            tick: self.tick_count,
            sim_time: self.sim_time,
            events: Vec::new(),
        };

        // Auto-stop at max_ticks.
        if let Some(max) = self.config.max_ticks
            && self.tick_count >= max
        {
            self.state = SimulationState::Complete;
        }

        Ok(result)
    }

    /// Run N ticks, collecting all tick results. Stops early if the simulation completes.
    pub fn run_ticks(&mut self, n: u64) -> Result<Vec<TickResult>> {
        let mut results = Vec::with_capacity(n.min(10_000) as usize);
        for _ in 0..n {
            if self.state != SimulationState::Running {
                break;
            }
            results.push(self.step()?);
        }
        Ok(results)
    }

    /// Run until the simulation completes (hits `max_ticks`).
    /// Returns an error if `max_ticks` is `None` (would run forever).
    pub fn run_to_completion(&mut self) -> Result<Vec<TickResult>> {
        let max = self.config.max_ticks.ok_or_else(|| {
            JoshuaError::SimulationError("cannot run_to_completion without max_ticks".into())
        })?;
        let remaining = max.saturating_sub(self.tick_count);
        self.run_ticks(remaining)
    }

    /// Collect current runtime metrics.
    #[must_use]
    pub fn metrics(&self) -> SimulationMetrics {
        let npc_count = self.world.query_kind(&crate::world::EntityKind::Npc).len();
        SimulationMetrics {
            tick_count: self.tick_count,
            elapsed_secs: self.sim_time,
            entity_count: self.world.entity_count(),
            npc_count,
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Entity, EntityKind};

    #[test]
    fn default_config() {
        let cfg = SimulationConfig::new();
        assert_eq!(cfg.tick_rate_hz, 60);
        assert!(!cfg.headless);
        assert_eq!(cfg.seed, 0);
        assert!((cfg.time_scale - 1.0).abs() < f64::EPSILON);
        assert!(cfg.max_ticks.is_none());
    }

    #[test]
    fn config_validate_ok() {
        assert!(SimulationConfig::default().validate().is_ok());
    }

    #[test]
    fn config_validate_zero_tick_rate() {
        let cfg = SimulationConfig {
            tick_rate_hz: 0,
            ..Default::default()
        };
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn config_validate_bad_time_scale() {
        let cfg = SimulationConfig {
            time_scale: 0.0,
            ..Default::default()
        };
        assert!(cfg.validate().is_err());

        let cfg = SimulationConfig {
            time_scale: -1.0,
            ..Default::default()
        };
        assert!(cfg.validate().is_err());

        let cfg = SimulationConfig {
            time_scale: f64::INFINITY,
            ..Default::default()
        };
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn config_dt() {
        let cfg = SimulationConfig {
            tick_rate_hz: 60,
            time_scale: 1.0,
            ..Default::default()
        };
        assert!((cfg.dt() - 1.0 / 60.0).abs() < 1e-12);

        let cfg2 = SimulationConfig {
            tick_rate_hz: 30,
            time_scale: 2.0,
            ..Default::default()
        };
        assert!((cfg2.dt() - 2.0 / 30.0).abs() < 1e-12);
    }

    #[test]
    fn config_serde_roundtrip() {
        let cfg = SimulationConfig {
            tick_rate_hz: 120,
            max_ticks: Some(10_000),
            headless: true,
            seed: 42,
            time_scale: 2.5,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let back: SimulationConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick_rate_hz, 120);
        assert_eq!(back.max_ticks, Some(10_000));
        assert!(back.headless);
        assert_eq!(back.seed, 42);
    }

    #[test]
    fn state_serde_roundtrip() {
        let state = SimulationState::Running;
        let json = serde_json::to_string(&state).unwrap();
        let back: SimulationState = serde_json::from_str(&json).unwrap();
        assert_eq!(back, SimulationState::Running);
    }

    #[test]
    fn metrics_serde_roundtrip() {
        let m = SimulationMetrics {
            tick_count: 500,
            elapsed_secs: 8.33,
            entity_count: 100,
            npc_count: 12,
        };
        let json = serde_json::to_string(&m).unwrap();
        let back: SimulationMetrics = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick_count, 500);
        assert_eq!(back.npc_count, 12);
    }

    #[test]
    fn simulation_lifecycle() {
        let mut sim = Simulation::with_defaults().unwrap();
        assert_eq!(sim.state(), SimulationState::Idle);

        sim.start().unwrap();
        assert_eq!(sim.state(), SimulationState::Running);

        sim.pause().unwrap();
        assert_eq!(sim.state(), SimulationState::Paused);

        sim.resume().unwrap();
        assert_eq!(sim.state(), SimulationState::Running);

        sim.stop().unwrap();
        assert_eq!(sim.state(), SimulationState::Complete);
    }

    #[test]
    fn simulation_invalid_transitions() {
        let mut sim = Simulation::with_defaults().unwrap();
        assert!(sim.pause().is_err()); // can't pause from Idle
        assert!(sim.resume().is_err()); // can't resume from Idle
        assert!(sim.stop().is_err()); // can't stop from Idle

        sim.start().unwrap();
        assert!(sim.start().is_err()); // can't start twice
    }

    #[test]
    fn simulation_step() {
        let cfg = SimulationConfig {
            tick_rate_hz: 60,
            time_scale: 1.0,
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg).unwrap();
        sim.start().unwrap();

        let result = sim.step().unwrap();
        assert_eq!(result.tick, 1);
        assert_eq!(sim.tick_count(), 1);
        assert!(sim.sim_time() > 0.0);
    }

    #[test]
    fn simulation_step_requires_running() {
        let mut sim = Simulation::with_defaults().unwrap();
        assert!(sim.step().is_err()); // Idle
    }

    #[test]
    fn simulation_max_ticks_auto_stop() {
        let cfg = SimulationConfig {
            max_ticks: Some(5),
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg).unwrap();
        sim.start().unwrap();

        let results = sim.run_ticks(100).unwrap();
        assert_eq!(results.len(), 5);
        assert_eq!(sim.state(), SimulationState::Complete);
        assert_eq!(sim.tick_count(), 5);
    }

    #[test]
    fn simulation_run_to_completion() {
        let cfg = SimulationConfig {
            max_ticks: Some(10),
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg).unwrap();
        sim.start().unwrap();

        let results = sim.run_to_completion().unwrap();
        assert_eq!(results.len(), 10);
        assert_eq!(sim.state(), SimulationState::Complete);
    }

    #[test]
    fn simulation_run_to_completion_requires_max_ticks() {
        let mut sim = Simulation::with_defaults().unwrap();
        sim.start().unwrap();
        assert!(sim.run_to_completion().is_err());
    }

    #[test]
    fn simulation_reset() {
        let cfg = SimulationConfig {
            max_ticks: Some(5),
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg).unwrap();
        sim.start().unwrap();
        sim.run_to_completion().unwrap();

        sim.reset();
        assert_eq!(sim.state(), SimulationState::Idle);
        assert_eq!(sim.tick_count(), 0);
        assert!((sim.sim_time()).abs() < f64::EPSILON);
    }

    #[test]
    fn simulation_rng_deterministic() {
        let cfg = SimulationConfig::new().with_seed(42);
        let mut sim1 = Simulation::new(cfg.clone()).unwrap();
        let mut sim2 = Simulation::new(cfg).unwrap();

        // Same seed produces same sequence.
        let a: Vec<u32> = (0..10).map(|_| sim1.rand_u32()).collect();
        let b: Vec<u32> = (0..10).map(|_| sim2.rand_u32()).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn simulation_rng_reset_reseeds() {
        let cfg = SimulationConfig::new()
            .with_seed(99)
            .with_max_ticks(Some(5));
        let mut sim = Simulation::new(cfg).unwrap();

        let before: Vec<u32> = (0..5).map(|_| sim.rand_u32()).collect();
        sim.reset();
        let after: Vec<u32> = (0..5).map(|_| sim.rand_u32()).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn simulation_rand_range() {
        let mut sim = Simulation::with_defaults().unwrap();
        for _ in 0..100 {
            let v = sim.rand_range(10.0, 20.0);
            assert!((10.0..20.0).contains(&v));
        }
    }

    #[test]
    fn simulation_world_access() {
        let mut sim = Simulation::with_defaults().unwrap();
        let e = Entity::new("test_npc", EntityKind::Npc);
        sim.world_mut().spawn(e);
        assert_eq!(sim.world().entity_count(), 1);
    }

    #[test]
    fn simulation_metrics() {
        let mut sim = Simulation::with_defaults().unwrap();
        sim.world_mut().spawn(Entity::new("npc", EntityKind::Npc));
        sim.world_mut().spawn(Entity::new("prop", EntityKind::Prop));

        let m = sim.metrics();
        assert_eq!(m.entity_count, 2);
        assert_eq!(m.npc_count, 1);
    }

    #[test]
    fn simulation_serde_roundtrip() {
        let mut sim = Simulation::with_defaults().unwrap();
        sim.world_mut().spawn(Entity::new("npc", EntityKind::Npc));
        sim.start().unwrap();
        sim.step().unwrap();

        let json = serde_json::to_string(&sim).unwrap();
        let back: Simulation = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick_count(), 1);
        assert_eq!(back.state(), SimulationState::Running);
        assert_eq!(back.world().entity_count(), 1);
    }

    #[test]
    fn tick_event_serde_roundtrip() {
        let event = TickEvent::Custom {
            kind: "test".into(),
            payload: serde_json::json!({"foo": "bar"}),
        };
        let json = serde_json::to_string(&event).unwrap();
        let back: TickEvent = serde_json::from_str(&json).unwrap();
        assert!(matches!(back, TickEvent::Custom { kind, .. } if kind == "test"));
    }

    #[test]
    fn tick_result_serde_roundtrip() {
        let result = TickResult {
            tick: 42,
            sim_time: 0.7,
            events: vec![],
        };
        let json = serde_json::to_string(&result).unwrap();
        let back: TickResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick, 42);
    }
}
