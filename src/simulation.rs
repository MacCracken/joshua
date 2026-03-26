//! Core simulation types — tick loop configuration, state tracking, and metrics.

use serde::{Deserialize, Serialize};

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
}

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
}
