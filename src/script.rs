//! Scripting — describe, register and run scripts.
//!
//! The types here work without any feature. The `sandbox` feature adds [`ScriptRunner`], which
//! runs Lua, WASM and other scripts in a kavach sandbox.

#[cfg(feature = "sandbox")]
mod runner;

#[cfg(feature = "sandbox")]
pub use runner::{EVENT_VARIABLE, ScriptCall, ScriptRunner};

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{JoshuaError, Result};
use crate::npc::NpcAction;

// ---------------------------------------------------------------------------
// ScriptId
// ---------------------------------------------------------------------------

/// Unique identifier for a loaded script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ScriptId(pub Uuid);

impl ScriptId {
    /// Generate a new random script ID.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for ScriptId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ScriptId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ---------------------------------------------------------------------------
// ScriptLanguage
// ---------------------------------------------------------------------------

/// Supported scripting languages.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ScriptLanguage {
    /// WebAssembly (compiled from any language).
    Wasm,
    /// Lua (embedded interpreter).
    Lua,
    /// Custom / other language.
    Custom(String),
}

// ---------------------------------------------------------------------------
// ScriptConfig
// ---------------------------------------------------------------------------

/// Configuration for a script module.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScriptConfig {
    /// Unique ID.
    pub id: ScriptId,
    /// Human-readable name.
    pub name: String,
    /// Source path or identifier.
    pub source: String,
    /// Script language.
    pub language: ScriptLanguage,
    /// Whether hot reload is enabled for this script.
    pub hot_reload: bool,
    /// Maximum execution time per call in milliseconds.
    pub timeout_ms: u64,
    /// Memory limit in bytes (0 = unlimited).
    pub memory_limit: u64,
    /// Arbitrary metadata.
    #[serde(default, serialize_with = "crate::serde_util::sorted_map")]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ScriptConfig {
    /// Create a new WASM script config with sensible defaults.
    #[must_use]
    pub fn wasm(name: impl Into<String>, source: impl Into<String>) -> Self {
        Self::new(name, source, ScriptLanguage::Wasm)
    }

    /// Create a new script config with the same defaults for any language.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        source: impl Into<String>,
        language: ScriptLanguage,
    ) -> Self {
        Self {
            id: ScriptId::new(),
            name: name.into(),
            source: source.into(),
            language,
            hot_reload: false,
            timeout_ms: 1000,
            memory_limit: 16 * 1024 * 1024, // 16 MiB
            metadata: HashMap::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// ScriptEvent
// ---------------------------------------------------------------------------

/// Events that a script can emit or receive.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ScriptEvent {
    /// Script was loaded successfully.
    Loaded {
        /// Script identifier.
        script_id: ScriptId,
    },
    /// Script was unloaded.
    Unloaded {
        /// Script identifier.
        script_id: ScriptId,
    },
    /// Script was reloaded (hot reload).
    Reloaded {
        /// Script identifier.
        script_id: ScriptId,
    },
    /// Script execution error.
    Error {
        /// Script identifier.
        script_id: ScriptId,
        /// Error message.
        message: String,
    },
    /// Script emitted a custom event.
    Custom {
        /// Script identifier.
        script_id: ScriptId,
        /// Event kind tag.
        kind: String,
        /// Event payload.
        payload: serde_json::Value,
    },
}

impl ScriptEvent {
    /// The NPC action that a script has answered with, in an event of the kind `action`.
    ///
    /// Returns `None` for other events, and an error if the payload is not an action.
    #[must_use]
    pub fn npc_action(&self) -> Option<Result<NpcAction>> {
        match self {
            Self::Custom { kind, payload, .. } if kind == "action" => {
                Some(NpcAction::deserialize(payload).map_err(|e| {
                    JoshuaError::ScriptError(format!("{payload} is not an action: {e}"))
                }))
            }
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// ScriptState
// ---------------------------------------------------------------------------

/// Runtime state of a loaded script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ScriptState {
    /// Loaded and ready to execute.
    Ready,
    /// Currently executing.
    Running,
    /// Paused (won't be called until resumed).
    Paused,
    /// Encountered an error and is stopped.
    Errored,
    /// Unloaded.
    Unloaded,
}

// ---------------------------------------------------------------------------
// ScriptHandle
// ---------------------------------------------------------------------------

/// A handle to a loaded script — tracks its config and runtime state.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScriptHandle {
    /// Configuration.
    pub config: ScriptConfig,
    /// Current state.
    pub state: ScriptState,
    /// Number of times this script has been called.
    pub call_count: u64,
    /// Error message if the script is in the `Errored` state.
    pub error_message: Option<String>,
}

impl ScriptHandle {
    /// Create a new handle in the `Ready` state.
    #[must_use]
    pub fn new(config: ScriptConfig) -> Self {
        Self {
            config,
            state: ScriptState::Ready,
            call_count: 0,
            error_message: None,
        }
    }
}

// ---------------------------------------------------------------------------
// ScriptRegistry
// ---------------------------------------------------------------------------

/// Registry of loaded scripts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScriptRegistry {
    scripts: BTreeMap<ScriptId, ScriptHandle>,
}

impl ScriptRegistry {
    /// Create an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a script. Returns its ID.
    pub fn register(&mut self, config: ScriptConfig) -> ScriptId {
        let id = config.id;
        self.scripts.insert(id, ScriptHandle::new(config));
        id
    }

    /// Unregister a script by ID. Returns the handle if it existed.
    pub fn unregister(&mut self, id: ScriptId) -> Option<ScriptHandle> {
        self.scripts.remove(&id)
    }

    /// Get a script handle by ID.
    #[must_use]
    pub fn get(&self, id: ScriptId) -> Option<&ScriptHandle> {
        self.scripts.get(&id)
    }

    /// Get a mutable script handle by ID.
    pub fn get_mut(&mut self, id: ScriptId) -> Option<&mut ScriptHandle> {
        self.scripts.get_mut(&id)
    }

    /// Number of registered scripts.
    #[must_use]
    pub fn count(&self) -> usize {
        self.scripts.len()
    }

    /// Iterate over all script handles, by ascending ID.
    pub fn iter(&self) -> impl Iterator<Item = (&ScriptId, &ScriptHandle)> {
        self.scripts.iter()
    }

    /// Find a script by name. If several have it, returns the one with the lowest ID.
    #[must_use]
    pub fn find_by_name(&self, name: &str) -> Option<&ScriptHandle> {
        self.scripts.values().find(|h| h.config.name == name)
    }

    /// Make a script ready again, for example after an error was fixed.
    pub fn reset(&mut self, id: ScriptId) -> Result<()> {
        let handle = self
            .scripts
            .get_mut(&id)
            .ok_or_else(|| JoshuaError::ScriptError(format!("script {id} not found")))?;
        handle.state = ScriptState::Ready;
        handle.error_message = None;
        Ok(())
    }

    /// Mark a script as errored.
    pub fn mark_error(&mut self, id: ScriptId, message: &str) -> Result<()> {
        let handle = self
            .scripts
            .get_mut(&id)
            .ok_or_else(|| JoshuaError::ScriptError(format!("script {id} not found")))?;
        handle.state = ScriptState::Errored;
        handle.error_message = Some(message.to_owned());
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_id_display() {
        let id = ScriptId::new();
        assert!(!id.to_string().is_empty());
    }

    #[test]
    fn script_id_serde_roundtrip() {
        let id = ScriptId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: ScriptId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }

    #[test]
    fn script_config_serde_roundtrip() {
        let cfg = ScriptConfig::wasm("test", "test.wasm");
        let json = serde_json::to_string(&cfg).unwrap();
        let back: ScriptConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "test");
        assert_eq!(back.language, ScriptLanguage::Wasm);
    }

    #[test]
    fn script_event_serde_roundtrip() {
        let events = vec![
            ScriptEvent::Loaded {
                script_id: ScriptId::new(),
            },
            ScriptEvent::Error {
                script_id: ScriptId::new(),
                message: "oops".into(),
            },
            ScriptEvent::Custom {
                script_id: ScriptId::new(),
                kind: "test".into(),
                payload: serde_json::json!({}),
            },
        ];
        for event in events {
            let json = serde_json::to_string(&event).unwrap();
            let _back: ScriptEvent = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn script_state_serde_roundtrip() {
        for state in [
            ScriptState::Ready,
            ScriptState::Running,
            ScriptState::Paused,
            ScriptState::Errored,
            ScriptState::Unloaded,
        ] {
            let json = serde_json::to_string(&state).unwrap();
            let back: ScriptState = serde_json::from_str(&json).unwrap();
            assert_eq!(state, back);
        }
    }

    #[test]
    fn script_registry_lifecycle() {
        let mut reg = ScriptRegistry::new();
        assert_eq!(reg.count(), 0);

        let cfg = ScriptConfig::wasm("ai_brain", "brain.wasm");
        let id = cfg.id;
        reg.register(cfg);
        assert_eq!(reg.count(), 1);

        let handle = reg.get(id).unwrap();
        assert_eq!(handle.state, ScriptState::Ready);
        assert_eq!(handle.config.name, "ai_brain");

        assert!(reg.find_by_name("ai_brain").is_some());
        assert!(reg.find_by_name("nonexistent").is_none());

        reg.mark_error(id, "test error").unwrap();
        let errored = reg.get(id).unwrap();
        assert_eq!(errored.state, ScriptState::Errored);
        assert_eq!(errored.error_message.as_deref(), Some("test error"));

        reg.unregister(id);
        assert_eq!(reg.count(), 0);
    }

    #[test]
    fn script_registry_serde_roundtrip() {
        let mut reg = ScriptRegistry::new();
        reg.register(ScriptConfig::wasm("s1", "s1.wasm"));
        let json = serde_json::to_string(&reg).unwrap();
        let back: ScriptRegistry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.count(), 1);
    }

    #[test]
    fn script_handle_serde_roundtrip() {
        let handle = ScriptHandle::new(ScriptConfig::wasm("test", "test.wasm"));
        let json = serde_json::to_string(&handle).unwrap();
        let back: ScriptHandle = serde_json::from_str(&json).unwrap();
        assert_eq!(back.config.name, "test");
    }

    #[test]
    fn script_language_serde_roundtrip() {
        let langs = vec![
            ScriptLanguage::Wasm,
            ScriptLanguage::Lua,
            ScriptLanguage::Custom("python".into()),
        ];
        for lang in langs {
            let json = serde_json::to_string(&lang).unwrap();
            let _back: ScriptLanguage = serde_json::from_str(&json).unwrap();
        }
    }
}
