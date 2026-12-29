//! # Joshua
//!
//! **Joshua** (WarGames: "Shall we play a game?") — AI-native game manager and
//! simulation runtime for the AGNOS ecosystem.
//!
//! Joshua is NOT a game engine — that's [kiran](https://github.com/MacCracken/kiran).
//! Joshua is the game manager layer that sits on top of it. It provides:
//!
//! - **Headless simulation** — deterministic tick loop for training and testing
//! - **NPCs** — perception, memory, scripted and rule-based actions, walking and talking;
//!   emotions and relationships via bhava (`npc`), instincts via jantu (`creature`),
//!   pathfinding via raasta (`navigation`)
//! - **Deterministic replay** — frame recording and playback
//! - **Scene format** — TOML-based scene definitions and entity templates
//! - **Engine bridge** — entity sync and scene conversion for kiran (`engine`)
//!
//! - **Physics** — rigid bodies and collisions via impetus (`physics`)
//! - **Language models** — an agnosai agent decides for each AI-driven NPC (`npc`), under the
//!   eyes of t-ron (`security`)
//! - **Scripts** — Lua and WASM in a kavach sandbox (`sandbox`)
//! - **Multiplayer** — sessions over TCP with majra (`multiplayer`)
//! - **Audit trail** — signed proof of what happened in a run, via libro (`audit`)
//! - **Video** — film a simulation, or watch a video, via tarang (`media`)
//! - **Editor** — change scenes with undo and redo. The user interface is up to the application
//!
//! # Determinism
//!
//! The same seed and the same inputs give the same results, down to the bytes of a saved
//! [`Simulation`], and a saved simulation continues like the original. This needs three
//! things from the application:
//!
//! - Random numbers come from [`Simulation::rng`].
//! - Entity IDs come from [`Simulation::next_entity_id`] or [`Simulation::load_scene`].
//!   [`Entity::new`] gives an entity a different ID in every run.
//! - NPCs are updated in a fixed order, with [`Npc::with_tick_secs`] set to the tick length.
//!
//! What comes from outside is different every time: players, language models and scripts.
//! Record it as [`InputEntry`] to replay a run.
//!
//! ```
//! use joshua::{SceneDefinition, Simulation, SimulationConfig, SimulationState};
//!
//! let scene = SceneDefinition::from_toml(r#"
//!     name = "Gate"
//!     seed = 1983
//!
//!     [[entities]]
//!     name = "guard"
//!     kind = "Npc"
//!     npc = { personality_prompt = "You guard the gate." }
//! "#)?;
//!
//! let mut sim = Simulation::new(SimulationConfig::new().with_max_ticks(Some(60)))?;
//! let mut npcs = sim.load_scene(&scene)?;
//! sim.start()?;
//! npcs[0].decide(joshua::NpcAction::Move { x: 2.0, y: 0.0, z: 0.0 });
//! while sim.state() == SimulationState::Running {
//!     sim.tick_npcs(&mut npcs)?;
//!     let result = sim.step()?;
//!     // `result.events` says what has happened.
//! }
//! assert_eq!(sim.world().get(npcs[0].entity_id).unwrap().position, [2.0, 0.0, 0.0]);
//! assert_eq!(sim.tick_count(), 60);
//! # Ok::<(), joshua::JoshuaError>(())
//! ```

#![warn(missing_docs)]
#![forbid(unsafe_code)]

#[cfg(feature = "audit")]
pub mod audit;
#[cfg(any(
    feature = "multiplayer",
    feature = "npc",
    feature = "sandbox",
    feature = "security"
))]
mod blocking;
pub mod creature;
pub mod editor;
pub mod engine;
pub mod error;
#[cfg(feature = "media")]
pub mod media;
pub mod multiplayer;
pub mod navigation;
pub mod npc;
pub mod physics;
pub mod replay;
pub mod rng;
pub mod scene;
pub mod script;
#[cfg(feature = "security")]
pub mod security;
mod serde_util;
pub mod simulation;
pub mod world;

#[cfg(feature = "logging")]
pub mod logging;

#[cfg(feature = "audit")]
pub use audit::AuditTrail;
#[cfg(feature = "creature")]
pub use creature::{CreatureState, DriveLevel, Instinct, InstinctType, SocialRole, SurvivalState};
pub use editor::{EditorCommand, EditorMode, EditorState, InspectorPanel, SceneEditor, Selection};
pub use engine::{EngineConfig, EngineEntityMapping, RenderHint};
#[cfg(feature = "engine")]
pub use engine::{
    EntityMap, JoshuaBridgeMapResource, JoshuaSimulationResource, JoshuaSystem, KiranBridge,
    from_kiran_scene, to_kiran_scene,
};
pub use error::{JoshuaError, Result};
#[cfg(feature = "multiplayer")]
pub use multiplayer::{GameClient, GameServer, NetConfig, ServerEvent};
pub use multiplayer::{
    NetMessage, PlayerId, PlayerInfo, Session, SessionConfig, SessionId, SessionState,
};
#[cfg(feature = "navigation")]
pub use navigation::{GridPos, NavGrid, NavPath, Navigator, PathTarget};
#[cfg(feature = "npc")]
pub use npc::ai::{AiConfig, AiDecision, AiDirector, AiOutcome};
pub use npc::{
    MemoryEntry, Npc, NpcAction, NpcConfig, NpcId, NpcMemory, NpcRule, PerceivedEntity, Perception,
    ReasoningStrategy,
};
pub use physics::{
    BodyType, ColliderShape, PhysicsBridge, PhysicsConfig, PhysicsEvent, PhysicsMaterial,
    RigidBodyDesc,
};
#[cfg(feature = "physics")]
pub use physics::{ImpetusBridge, PhysicsRayHit};
pub use replay::{
    FrameRecord, InputEntry, REPLAY_VERSION, Recording, ReplayHeader, ReplayPlayer, ReplayRecorder,
};
pub use rng::SimRng;
pub use scene::{EntityTemplate, SceneDefinition, SceneEntity, SceneNpcConfig};
#[cfg(feature = "sandbox")]
pub use script::{ScriptCall, ScriptRunner};
pub use script::{
    ScriptConfig, ScriptEvent, ScriptHandle, ScriptId, ScriptLanguage, ScriptRegistry, ScriptState,
};
pub use simulation::{
    Simulation, SimulationConfig, SimulationMetrics, SimulationState, TickEvent, TickResult,
};
pub use world::{Entity, EntityId, EntityKind, World, WorldSnapshot};
