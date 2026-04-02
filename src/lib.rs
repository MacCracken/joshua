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

pub mod creature;
pub mod editor;
pub mod engine;
pub mod error;
pub mod multiplayer;
pub mod navigation;
pub mod npc;
pub mod physics;
pub mod replay;
pub mod scene;
pub mod script;
pub mod simulation;
pub mod world;

#[cfg(feature = "logging")]
pub mod logging;

#[cfg(feature = "creature")]
pub use creature::{CreatureState, DriveLevel, Instinct, InstinctType, SocialRole, SurvivalState};
pub use editor::{EditorCommand, EditorMode, EditorState, InspectorPanel, Selection};
pub use engine::{EngineConfig, EngineEntityMapping, RenderHint};
#[cfg(feature = "engine")]
pub use engine::{
    EntityMap, JoshuaBridgeMapResource, JoshuaSimulationResource, JoshuaSystem, KiranBridge,
    from_kiran_scene, to_kiran_scene,
};
pub use error::{JoshuaError, Result};
pub use multiplayer::{
    NetMessage, PlayerId, PlayerInfo, Session, SessionConfig, SessionId, SessionState,
};
#[cfg(feature = "navigation")]
pub use navigation::{GridPos, NavGrid, NavPath, Navigator, PathTarget};
pub use npc::{
    MemoryEntry, Npc, NpcAction, NpcConfig, NpcId, NpcMemory, NpcRule, PerceivedEntity, Perception,
    ReasoningStrategy,
};
pub use physics::{
    BodyType, ColliderShape, PhysicsConfig, PhysicsEvent, PhysicsMaterial, RigidBodyDesc,
};
pub use replay::{FrameRecord, InputEntry, Recording, ReplayHeader, ReplayPlayer, ReplayRecorder};
pub use scene::{EntityTemplate, SceneDefinition, SceneEntity, SceneNpcConfig};
pub use script::{
    ScriptConfig, ScriptEvent, ScriptHandle, ScriptId, ScriptLanguage, ScriptRegistry, ScriptState,
};
pub use simulation::{
    Simulation, SimulationConfig, SimulationMetrics, SimulationState, TickEvent, TickResult,
};
pub use world::{Entity, EntityId, EntityKind, World, WorldSnapshot};
