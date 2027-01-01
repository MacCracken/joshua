//! Core simulation — deterministic tick loop, headless mode, time scaling, and metrics.

use serde::{Deserialize, Serialize};
use tracing::{debug, instrument, trace};

use crate::error::{JoshuaError, Result};
use crate::npc::{Npc, NpcAction};
use crate::physics::{PhysicsBridge, PhysicsEvent};
use crate::rng::SimRng;
use crate::scene::SceneDefinition;
use crate::world::{Entity, EntityId, EntityKind, World};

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
    /// Simulated seconds elapsed (the same as [`Simulation::sim_time`]).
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
    /// An NPC has begun something.
    NpcAction {
        /// NPC identifier.
        npc_id: crate::npc::NpcId,
        /// The action taken.
        action: crate::npc::NpcAction,
    },
    /// Something happened in the physics simulation.
    Physics {
        /// What happened.
        event: PhysicsEvent,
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
    /// Simulation time after this tick.
    pub sim_time: f64,
    /// Events that were emitted since the previous tick, in order. See
    /// [`Simulation::emit`].
    pub events: Vec<TickEvent>,
}

// ---------------------------------------------------------------------------
// Simulation
// ---------------------------------------------------------------------------

/// The simulation runtime — owns the world and drives the deterministic tick loop.
///
/// A simulation can be saved with serde at any time. After loading, it continues exactly
/// like the original: the state of the random number generator is part of it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "SimulationData")]
#[non_exhaustive]
pub struct Simulation {
    config: SimulationConfig,
    state: SimulationState,
    world: World,
    tick_count: u64,
    sim_time: f64,
    rng: SimRng,
    /// Number of IDs handed out by `next_entity_id`.
    ids_issued: u64,
    /// Events for the result of the next tick.
    pending_events: Vec<TickEvent>,
}

/// A saved simulation before it was checked. The fields with a default are missing in
/// files from 0.1.0.
#[derive(Deserialize)]
#[serde(rename = "Simulation")]
struct SimulationData {
    config: SimulationConfig,
    state: SimulationState,
    world: World,
    tick_count: u64,
    #[serde(default)]
    rng: Option<SimRng>,
    #[serde(default)]
    ids_issued: u64,
    #[serde(default)]
    pending_events: Vec<TickEvent>,
}

impl TryFrom<SimulationData> for Simulation {
    type Error = JoshuaError;

    fn try_from(data: SimulationData) -> Result<Self> {
        data.config.validate()?;
        let mut sim = Self {
            rng: data
                .rng
                .unwrap_or_else(|| SimRng::new(data.config.seed, data.tick_count)),
            config: data.config,
            state: data.state,
            world: data.world,
            tick_count: data.tick_count,
            sim_time: 0.0,
            ids_issued: data.ids_issued,
            pending_events: data.pending_events,
        };
        sim.update_sim_time();
        Ok(sim)
    }
}

impl Simulation {
    /// Create a new simulation with the given config.
    pub fn new(config: SimulationConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            rng: SimRng::new(config.seed, 0),
            config,
            state: SimulationState::Idle,
            world: World::new(),
            tick_count: 0,
            sim_time: 0.0,
            ids_issued: 0,
            pending_events: Vec::new(),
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

    /// The simulation time in seconds: the number of ticks times
    /// [`dt`](SimulationConfig::dt).
    #[must_use]
    pub fn sim_time(&self) -> f64 {
        self.sim_time
    }

    fn update_sim_time(&mut self) {
        // Adding up dt would add up its rounding error, too.
        self.sim_time = self.tick_count as f64 * self.config.dt();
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

    /// Mutable access to the world.
    ///
    /// Changes made this way emit no events. Use [`spawn`](Self::spawn) and
    /// [`despawn`](Self::despawn) for entities that should appear in the tick results.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// An entity ID that is the same in every run with this seed and these calls, and that
    /// is not in use in the world.
    ///
    /// The IDs do not come from [`rng`](Self::rng), so this does not change what that
    /// gives.
    pub fn next_entity_id(&mut self) -> EntityId {
        loop {
            let id = EntityId::from_seed(self.config.seed, self.ids_issued);
            self.ids_issued += 1;
            if self.world.get(id).is_none() {
                return id;
            }
        }
    }

    /// Spawn an entity into the world and emit [`TickEvent::EntitySpawned`].
    pub fn spawn(&mut self, entity: Entity) -> EntityId {
        let entity_id = self.world.spawn(entity);
        self.emit(TickEvent::EntitySpawned { entity_id });
        entity_id
    }

    /// Remove an entity from the world. Emits [`TickEvent::EntityDespawned`] if it existed.
    pub fn despawn(&mut self, entity_id: EntityId) -> Option<Entity> {
        let entity = self.world.despawn(entity_id)?;
        self.emit(TickEvent::EntityDespawned { entity_id });
        Some(entity)
    }

    /// Add an event to the result of the next tick.
    ///
    /// [`tick_npcs`](Self::tick_npcs) and [`step_physics`](Self::step_physics) use this for
    /// what they do.
    pub fn emit(&mut self, event: TickEvent) {
        self.pending_events.push(event);
    }

    /// Set up a scene: use its seed, if it has one, and spawn its entities.
    ///
    /// Returns an [`Npc`] for each entity with an NPC configuration, in the order of the
    /// scene. They use the scene's reasoning strategies and this simulation's tick length.
    /// Entity and NPC IDs are the same in every run.
    ///
    /// Returns an error, and changes nothing, if the scene is not
    /// [valid](SceneDefinition::validate), or if it has a seed and the simulation has
    /// already started: the numbers drawn so far came from the old one.
    pub fn load_scene(&mut self, scene: &SceneDefinition) -> Result<Vec<Npc>> {
        scene.validate()?;
        if let Some(seed) = scene.seed {
            if self.state != SimulationState::Idle {
                return Err(JoshuaError::SimulationError(format!(
                    "cannot change the seed in state {:?}",
                    self.state
                )));
            }
            self.config.seed = seed;
            self.rng = SimRng::new(seed, 0);
            self.ids_issued = 0;
        }

        let tick_secs = self.config.dt();
        let mut npcs = Vec::new();
        for definition in &scene.entities {
            let entity_id = self.next_entity_id();
            let npc_id = crate::npc::NpcId::from_seed(self.config.seed, self.ids_issued);
            let (mut entity, npc) = scene.resolve(definition)?;
            entity.id = entity_id;
            self.spawn(entity);
            if let Some((mut config, strategy)) = npc {
                config.id = npc_id;
                npcs.push(Npc::new(config, entity_id, strategy).with_tick_secs(tick_secs));
            }
        }
        debug!(scene = %scene.name, npcs = npcs.len(), "scene loaded");
        Ok(npcs)
    }

    /// Let NPCs act for one tick, and carry out what they do. Call it before
    /// [`step`](Self::step).
    ///
    /// First, all NPCs look at the world and choose an action. None of them sees yet what the
    /// others do in this tick. Then, in order:
    ///
    /// - [`Move`](NpcAction::Move): the NPC walks straight to the place at its
    ///   [speed](crate::npc::NpcConfig::speed), and faces where it goes. It goes on in the next
    ///   ticks, until it arrives, waits or decides to go elsewhere. To find a way around
    ///   obstacles, use [`tick_npcs_on`](Self::tick_npcs_on).
    /// - [`Speak`](NpcAction::Speak): the other NPCs remember it, if the speaker is within their
    ///   perception radius.
    /// - [`Interact`](NpcAction::Interact): what this does is up to the game. It gets the event.
    ///
    /// What an NPC begins is emitted as [`TickEvent::NpcAction`]. Waiting, thinking and going on
    /// are not.
    ///
    /// NPCs whose entity is inactive or gone do nothing. Returns an error if the simulation is
    /// not running.
    pub fn tick_npcs(&mut self, npcs: &mut [Npc]) -> Result<()> {
        self.tick_npcs_on(npcs, |_, to| Some(vec![to]))
    }

    /// Like [`tick_npcs`](Self::tick_npcs), with a function that finds the way from one
    /// place to another.
    ///
    /// It returns the points to pass, with the destination at the end, or `None` if there is no
    /// way. The NPC stays where it is then, and remembers it. With the `navigation` feature, use
    /// `|from, to| navigator.route(from, to)`.
    pub fn tick_npcs_on(
        &mut self,
        npcs: &mut [Npc],
        route: impl Fn([f64; 3], [f64; 3]) -> Option<Vec<[f64; 3]>>,
    ) -> Result<()> {
        if self.state != SimulationState::Running {
            return Err(JoshuaError::SimulationError(format!(
                "NPCs cannot act in state {:?}",
                self.state
            )));
        }
        let tick = self.tick_count + 1;
        let dt = self.config.dt();

        let mut actions = Vec::with_capacity(npcs.len());
        for npc in npcs.iter_mut() {
            let present = self.world.get(npc.entity_id).is_some_and(|e| e.active);
            actions.push(if present {
                Some(npc.tick(&self.world, tick)?)
            } else {
                None
            });
        }

        for (i, action) in actions.into_iter().enumerate() {
            let id = npcs[i].entity_id;
            let Some(action) = action else { continue };
            let Some(position) = self.world.get(id).map(|e| e.position) else {
                continue;
            };
            let begins = match &action {
                NpcAction::Move { x, y, z } => {
                    npcs[i].head_for(position, [*x, *y, *z], tick, &route)
                }
                NpcAction::Speak { message } => {
                    self.hear(npcs, i, message, tick);
                    true
                }
                NpcAction::Interact { .. } => true,
                NpcAction::Wait => {
                    npcs[i].stop();
                    false
                }
                NpcAction::Think => false,
            };
            let (new_position, yaw) = npcs[i].advance(position, dt);
            if let Some(yaw) = yaw
                && let Some(entity) = self.world.get_mut(id)
            {
                entity.rotation[1] = yaw;
            }
            if new_position != position
                && let Some(entity) = self.world.get_mut(id)
            {
                entity.position = new_position;
            }
            if begins {
                let npc_id = npcs[i].config.id;
                self.emit(TickEvent::NpcAction { npc_id, action });
            }
        }
        Ok(())
    }

    /// Let the NPCs around a speaker remember what was said.
    fn hear(&self, npcs: &mut [Npc], speaker: usize, message: &str, tick: u64) {
        let place = |npc: &Npc| {
            let entity = self.world.get(npc.entity_id)?;
            entity.active.then(|| entity.position_vec())
        };
        let Some(from) = place(&npcs[speaker]) else {
            return;
        };
        let source = npcs[speaker].config.name.clone();
        for (i, npc) in npcs.iter_mut().enumerate() {
            if i != speaker
                && place(npc).is_some_and(|p| p.distance(from) <= npc.config.perception_radius)
            {
                npc.memory.push(crate::npc::MemoryEntry::Received {
                    tick,
                    source: source.clone(),
                    content: message.to_owned(),
                });
            }
        }
    }

    /// Simulate the physics of one tick. Call it before [`step`](Self::step).
    ///
    /// Bodies follow entities that were moved or despawned, are simulated for the length of
    /// a tick, and move their entities. Collisions are emitted as [`TickEvent::Physics`].
    pub fn step_physics(&mut self, physics: &mut impl PhysicsBridge) -> Result<()> {
        physics.sync_from_world(&self.world)?;
        let events = physics.step(self.config.dt())?;
        physics.sync_to_world(&mut self.world)?;
        for event in events {
            self.emit(TickEvent::Physics { event });
        }
        Ok(())
    }

    /// Restart the RNG on a stream of its own for the current tick.
    ///
    /// Not needed after deserializing: the RNG state is saved with the simulation.
    pub fn reseed_rng(&mut self) {
        self.rng = SimRng::new(self.config.seed, self.tick_count);
    }

    /// The deterministic RNG, seeded from `SimulationConfig::seed`.
    ///
    /// Use this for all randomness within the simulation to ensure
    /// deterministic replay (same seed = same outputs).
    #[must_use]
    pub fn rng(&mut self) -> &mut SimRng {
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

    /// Start the simulation. Transitions from `Idle` to `Running`, or right on to
    /// `Complete` if `max_ticks` is 0.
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
                self.complete_at_max_ticks();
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

    fn complete_at_max_ticks(&mut self) {
        if self
            .config
            .max_ticks
            .is_some_and(|max| self.tick_count >= max)
        {
            self.state = SimulationState::Complete;
        }
    }

    /// Reset the simulation to `Idle`, clearing tick count, sim time and events that were
    /// not delivered yet, and re-seeding the RNG. Keeps the world intact.
    pub fn reset(&mut self) {
        self.state = SimulationState::Idle;
        self.tick_count = 0;
        self.sim_time = 0.0;
        self.ids_issued = 0;
        self.pending_events.clear();
        self.rng = SimRng::new(self.config.seed, 0);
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

        self.tick_count += 1;
        self.update_sim_time();
        trace!(tick = self.tick_count, sim_time = self.sim_time, "tick");

        let result = TickResult {
            tick: self.tick_count,
            sim_time: self.sim_time,
            events: std::mem::take(&mut self.pending_events),
        };
        self.complete_at_max_ticks();
        Ok(result)
    }

    /// Run N ticks, collecting all tick results. Stops early if the simulation completes.
    ///
    /// Returns an error if the simulation was not started or is paused.
    pub fn run_ticks(&mut self, n: u64) -> Result<Vec<TickResult>> {
        let mut results = Vec::with_capacity(n.min(10_000) as usize);
        for _ in 0..n {
            if self.state == SimulationState::Complete {
                break;
            }
            results.push(self.step()?);
        }
        Ok(results)
    }

    /// Run until the simulation completes (hits `max_ticks`).
    /// Returns an error if `max_ticks` is `None` (would run forever), or if the simulation
    /// was not started or is paused.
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
        let npc_count = self
            .world
            .entities()
            .filter(|e| e.active && e.kind == EntityKind::Npc)
            .count();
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

    #[test]
    fn events_are_delivered_once() {
        let mut sim = Simulation::with_defaults().unwrap();
        let id = sim.spawn(Entity::new("e", EntityKind::Prop));
        sim.start().unwrap();
        let events = sim.step().unwrap().events;
        assert!(matches!(events[..], [TickEvent::EntitySpawned { entity_id }] if entity_id == id));

        assert_eq!(sim.despawn(id).unwrap().id, id);
        assert!(sim.despawn(id).is_none());
        let events = sim.step().unwrap().events;
        assert!(
            matches!(events[..], [TickEvent::EntityDespawned { entity_id }] if entity_id == id)
        );
        assert!(sim.step().unwrap().events.is_empty());
    }

    #[test]
    fn reset_drops_pending_events() {
        let mut sim = Simulation::with_defaults().unwrap();
        sim.spawn(Entity::new("e", EntityKind::Prop));
        sim.reset();
        sim.start().unwrap();
        assert!(sim.step().unwrap().events.is_empty());
    }

    #[test]
    fn issued_ids_are_not_in_use() {
        let mut sim = Simulation::with_defaults().unwrap();
        let mut entity = Entity::new("e", EntityKind::Prop);
        entity.id = sim.next_entity_id();
        let first = sim.spawn(entity);
        sim.reset(); // counts from the start again, but keeps the world
        assert_ne!(sim.next_entity_id(), first);
    }

    #[test]
    fn sim_time_does_not_drift() {
        let config = SimulationConfig::new().with_tick_rate_hz(10);
        let mut sim = Simulation::new(config).unwrap();
        sim.start().unwrap();
        for _ in 0..1000 {
            sim.step().unwrap();
        }
        // Adding 0.1 a thousand times gives 99.9999999999986.
        assert_eq!(sim.sim_time(), 100.0);
    }

    #[test]
    fn simulation_reads_the_format_of_0_1_0() {
        let mut json = serde_json::to_value(Simulation::with_defaults().unwrap()).unwrap();
        let fields = json.as_object_mut().unwrap();
        for added in ["rng", "ids_issued", "pending_events"] {
            assert!(fields.remove(added).is_some());
        }
        let mut sim: Simulation = serde_json::from_value(json).unwrap();
        // As if `reseed_rng` had been called, which was needed then.
        let first = sim.rand_u32();
        sim.reseed_rng();
        assert_eq!(sim.rand_u32(), first);
    }

    #[test]
    fn load_scene_takes_over_the_seed_only_before_the_start() {
        let mut scene = SceneDefinition::new("s");
        scene.seed = Some(99);
        let mut sim = Simulation::with_defaults().unwrap();
        sim.load_scene(&scene).unwrap();
        assert_eq!(sim.seed(), 99);
        assert_eq!(sim.rand_u32(), SimRng::new(99, 0).next_u32());

        sim.start().unwrap();
        assert!(sim.load_scene(&scene).is_err());
        scene.seed = None;
        assert!(sim.load_scene(&scene).is_ok());
        assert_eq!(sim.seed(), 99);
    }
}
