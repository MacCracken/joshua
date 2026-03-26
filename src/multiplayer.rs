//! Multiplayer — session management, player info, messages, and synchronization.
//!
//! Core multiplayer types that work without the `majra` networking crate.
//! The `multiplayer` feature enables the actual network transport via majra.

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// SessionId / PlayerId
// ---------------------------------------------------------------------------

/// Unique identifier for a multiplayer session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub Uuid);

impl SessionId {
    /// Generate a new random session ID.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for SessionId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a player in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub Uuid);

impl PlayerId {
    /// Generate a new random player ID.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for PlayerId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ---------------------------------------------------------------------------
// PlayerInfo
// ---------------------------------------------------------------------------

/// Information about a player in a session.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlayerInfo {
    /// Unique player ID.
    pub id: PlayerId,
    /// Display name.
    pub name: String,
    /// The entity this player controls (if any).
    pub entity_id: Option<crate::world::EntityId>,
    /// Whether this player is the session host.
    pub is_host: bool,
    /// Arbitrary metadata.
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl PlayerInfo {
    /// Create a new player info with the given name.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: PlayerId::new(),
            name: name.into(),
            entity_id: None,
            is_host: false,
            metadata: HashMap::new(),
        }
    }

    /// Set this player as the host.
    #[must_use]
    pub fn with_host(mut self, is_host: bool) -> Self {
        self.is_host = is_host;
        self
    }
}

// ---------------------------------------------------------------------------
// SessionConfig
// ---------------------------------------------------------------------------

/// Configuration for a multiplayer session.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SessionConfig {
    /// Maximum number of players.
    pub max_players: usize,
    /// Whether the session is public (discoverable).
    pub public: bool,
    /// Session password (empty = no password).
    #[serde(default)]
    pub password: String,
    /// Tick rate for network sync (Hz).
    pub sync_rate_hz: u32,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            max_players: 16,
            public: true,
            password: String::new(),
            sync_rate_hz: 20,
        }
    }
}

// ---------------------------------------------------------------------------
// SessionState
// ---------------------------------------------------------------------------

/// Current state of a multiplayer session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SessionState {
    /// Lobby — waiting for players.
    Lobby,
    /// In-game — simulation running.
    InGame,
    /// Paused.
    Paused,
    /// Ended.
    Ended,
}

// ---------------------------------------------------------------------------
// NetMessage
// ---------------------------------------------------------------------------

/// A network message exchanged between players/server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NetMessage {
    /// Player joined the session.
    PlayerJoined {
        /// Player info.
        player: PlayerInfo,
    },
    /// Player left the session.
    PlayerLeft {
        /// Player ID.
        player_id: PlayerId,
    },
    /// Chat message.
    Chat {
        /// Sender.
        from: PlayerId,
        /// Message content.
        message: String,
    },
    /// Player input for a tick.
    PlayerInput {
        /// Sender.
        from: PlayerId,
        /// Tick this input is for.
        tick: u64,
        /// Serialized input payload.
        payload: serde_json::Value,
    },
    /// State sync from server to clients.
    StateSync {
        /// Tick number.
        tick: u64,
        /// Serialized world delta or snapshot.
        data: serde_json::Value,
    },
    /// Session state change.
    SessionStateChange {
        /// New session state.
        new_state: SessionState,
    },
}

// ---------------------------------------------------------------------------
// Session
// ---------------------------------------------------------------------------

/// A multiplayer session — manages players and state.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Session {
    /// Session ID.
    pub id: SessionId,
    /// Session name.
    pub name: String,
    /// Configuration.
    pub config: SessionConfig,
    /// Current state.
    pub state: SessionState,
    /// Connected players.
    pub players: HashMap<PlayerId, PlayerInfo>,
}

impl Session {
    /// Create a new session in the Lobby state.
    #[must_use]
    pub fn new(name: impl Into<String>, config: SessionConfig) -> Self {
        Self {
            id: SessionId::new(),
            name: name.into(),
            config,
            state: SessionState::Lobby,
            players: HashMap::new(),
        }
    }

    /// Number of connected players.
    #[must_use]
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Whether the session is full.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.players.len() >= self.config.max_players
    }

    /// Add a player to the session. Returns an error if full.
    pub fn add_player(&mut self, player: PlayerInfo) -> crate::error::Result<()> {
        if self.is_full() {
            return Err(crate::error::JoshuaError::SimulationError(
                "session is full".into(),
            ));
        }
        self.players.insert(player.id, player);
        Ok(())
    }

    /// Remove a player from the session.
    pub fn remove_player(&mut self, id: PlayerId) -> Option<PlayerInfo> {
        self.players.remove(&id)
    }

    /// Get a player by ID.
    #[must_use]
    pub fn get_player(&self, id: PlayerId) -> Option<&PlayerInfo> {
        self.players.get(&id)
    }

    /// Find the host player.
    #[must_use]
    pub fn host(&self) -> Option<&PlayerInfo> {
        self.players.values().find(|p| p.is_host)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_id_serde_roundtrip() {
        let id = SessionId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: SessionId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }

    #[test]
    fn player_id_serde_roundtrip() {
        let id = PlayerId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: PlayerId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }

    #[test]
    fn player_info_serde_roundtrip() {
        let info = PlayerInfo {
            id: PlayerId::new(),
            name: "Alice".into(),
            entity_id: None,
            is_host: true,
            metadata: HashMap::new(),
        };
        let json = serde_json::to_string(&info).unwrap();
        let back: PlayerInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "Alice");
        assert!(back.is_host);
    }

    #[test]
    fn session_config_serde_roundtrip() {
        let cfg = SessionConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: SessionConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.max_players, 16);
    }

    #[test]
    fn session_state_serde_roundtrip() {
        for state in [
            SessionState::Lobby,
            SessionState::InGame,
            SessionState::Paused,
            SessionState::Ended,
        ] {
            let json = serde_json::to_string(&state).unwrap();
            let back: SessionState = serde_json::from_str(&json).unwrap();
            assert_eq!(state, back);
        }
    }

    #[test]
    fn net_message_serde_roundtrip() {
        let messages = vec![
            NetMessage::PlayerLeft {
                player_id: PlayerId::new(),
            },
            NetMessage::Chat {
                from: PlayerId::new(),
                message: "hello".into(),
            },
            NetMessage::SessionStateChange {
                new_state: SessionState::InGame,
            },
        ];
        for msg in messages {
            let json = serde_json::to_string(&msg).unwrap();
            let _back: NetMessage = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn session_lifecycle() {
        let mut session = Session::new("test", SessionConfig::default());
        assert_eq!(session.state, SessionState::Lobby);
        assert_eq!(session.player_count(), 0);
        assert!(!session.is_full());

        let player = PlayerInfo {
            id: PlayerId::new(),
            name: "Bob".into(),
            entity_id: None,
            is_host: true,
            metadata: HashMap::new(),
        };
        let pid = player.id;
        session.add_player(player).unwrap();
        assert_eq!(session.player_count(), 1);

        assert!(session.host().is_some());
        assert_eq!(session.host().unwrap().name, "Bob");

        assert!(session.get_player(pid).is_some());
        session.remove_player(pid);
        assert_eq!(session.player_count(), 0);
    }

    #[test]
    fn session_full_rejects_player() {
        let cfg = SessionConfig {
            max_players: 1,
            ..Default::default()
        };
        let mut session = Session::new("tiny", cfg);

        let p1 = PlayerInfo {
            id: PlayerId::new(),
            name: "p1".into(),
            entity_id: None,
            is_host: true,
            metadata: HashMap::new(),
        };
        session.add_player(p1).unwrap();
        assert!(session.is_full());

        let p2 = PlayerInfo {
            id: PlayerId::new(),
            name: "p2".into(),
            entity_id: None,
            is_host: false,
            metadata: HashMap::new(),
        };
        assert!(session.add_player(p2).is_err());
    }

    #[test]
    fn session_serde_roundtrip() {
        let session = Session::new("test", SessionConfig::default());
        let json = serde_json::to_string(&session).unwrap();
        let back: Session = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "test");
    }
}
