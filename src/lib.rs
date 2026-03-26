//! # Joshua
//!
//! **Joshua** (WarGames: "Shall we play a game?") — AI-native game manager and
//! simulation runtime for the AGNOS ecosystem.
//!
//! Joshua is NOT a game engine — that's [kiran](https://github.com/MacCracken/kiran).
//! Joshua is the game manager layer that sits on top of kiran (engine) and impetus
//! (physics). It provides:
//!
//! - **AI NPCs** — perception, memory, reasoning, and action via agnosai + bhava
//! - **Headless simulation** — deterministic tick loop for training and testing
//! - **Deterministic replay** — frame recording, playback, seed management
//! - **Scene format** — TOML-based scene definitions and entity templates
//! - **WASM scripting** — sandboxed script execution via kavach
//! - **Visual editor** — scene editing and simulation controls (egui)
//! - **Multiplayer** — networked sessions via majra

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod error;
pub mod simulation;
pub mod npc;
pub mod world;
pub mod replay;
pub mod editor;
pub mod scene;
pub mod script;

#[cfg(feature = "logging")]
pub mod logging;

pub use error::{JoshuaError, Result};
pub use simulation::{SimulationConfig, SimulationState, SimulationMetrics};
pub use npc::{NpcId, NpcConfig, NpcAction};
