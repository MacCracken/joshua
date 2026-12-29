//! Multiplayer — session management, player info, and messages.
//!
//! The types here do not depend on a network. The `multiplayer` feature adds [`GameServer`]
//! and [`GameClient`], which connect a [`Session`] over TCP with the help of majra.

#[cfg(feature = "multiplayer")]
mod net;

#[cfg(feature = "multiplayer")]
pub use net::{GameClient, GameServer, NetConfig, ServerEvent};

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{JoshuaError, Result};
use crate::world::WorldSnapshot;

// ---------------------------------------------------------------------------
// SessionId / PlayerId
// ---------------------------------------------------------------------------

/// Unique identifier for a multiplayer session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
    #[serde(default, serialize_with = "crate::serde_util::sorted_map")]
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
///
/// `Debug` does not show the password. Serializing does include it, so that a saved session
/// stays protected: send [`Session::without_password`] to players.
#[derive(Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SessionConfig {
    /// Maximum number of players.
    pub max_players: usize,
    /// Whether the session is public (discoverable).
    pub public: bool,
    /// Session password (empty = no password). Checked by [`Session::join`].
    #[serde(default)]
    pub password: String,
    /// Tick rate for network sync (Hz).
    pub sync_rate_hz: u32,
}

impl SessionConfig {
    /// Whether a password is needed to join.
    #[must_use]
    pub fn has_password(&self) -> bool {
        !self.password.is_empty()
    }
}

impl fmt::Debug for SessionConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let password = if self.has_password() {
            "<set>"
        } else {
            "<none>"
        };
        f.debug_struct("SessionConfig")
            .field("max_players", &self.max_players)
            .field("public", &self.public)
            .field("password", &format_args!("{password}"))
            .field("sync_rate_hz", &self.sync_rate_hz)
            .finish()
    }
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

impl NetMessage {
    /// Create a [`StateSync`](Self::StateSync) message with a snapshot of the world.
    pub fn state_sync(snapshot: &WorldSnapshot) -> Result<Self> {
        Ok(Self::StateSync {
            tick: snapshot.tick,
            data: serde_json::to_value(snapshot)
                .map_err(|e| JoshuaError::NetworkError(e.to_string()))?,
        })
    }

    /// The snapshot in a message from [`state_sync`](Self::state_sync). `None` if it is another
    /// kind of message.
    #[must_use]
    pub fn snapshot(&self) -> Option<Result<WorldSnapshot>> {
        match self {
            Self::StateSync { data, .. } => Some(
                WorldSnapshot::deserialize(data)
                    .map_err(|e| JoshuaError::NetworkError(e.to_string())),
            ),
            _ => None,
        }
    }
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
    #[serde(serialize_with = "crate::serde_util::sorted_map")]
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

    /// Let a player join who sent the given password.
    ///
    /// Use this for players from the network. In addition to the checks of
    /// [`add_player`](Self::add_player), it returns an error if the password is wrong, or
    /// if the player claims to be the host.
    pub fn join(&mut self, player: PlayerInfo, password: &str) -> Result<()> {
        if self.config.has_password() && !same_bytes(&self.config.password, password) {
            return Err(JoshuaError::SimulationError("wrong password".into()));
        }
        if player.is_host {
            return Err(JoshuaError::SimulationError(
                "a player cannot join as the host".into(),
            ));
        }
        self.add_player(player)
    }

    /// Add a player to the session, without asking for the password.
    ///
    /// Returns an error if the session is full or has ended, if a player with this ID is
    /// already in it, or if it would get a second host.
    pub fn add_player(&mut self, player: PlayerInfo) -> Result<()> {
        let error = |message: &str| Err(JoshuaError::SimulationError(message.into()));
        if self.state == SessionState::Ended {
            return error("session has ended");
        }
        if self.players.contains_key(&player.id) {
            return error("player is already in the session");
        }
        if self.is_full() {
            return error("session is full");
        }
        if player.is_host && self.host().is_some() {
            return error("session already has a host");
        }
        self.players.insert(player.id, player);
        Ok(())
    }

    /// A copy of the session that is safe to send to players.
    ///
    /// The password is removed. To tell them that there is one, send
    /// [`SessionConfig::has_password`] along.
    #[must_use]
    pub fn without_password(&self) -> Self {
        let mut session = self.clone();
        session.config.password.clear();
        session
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

    /// Find the host player. There is none after the host has left, until another player is
    /// made the host.
    #[must_use]
    pub fn host(&self) -> Option<&PlayerInfo> {
        // `players` is public, so there could be several. Always return the same one.
        self.players
            .values()
            .filter(|p| p.is_host)
            .min_by_key(|p| p.id)
    }
}

/// Compare in a time that does not depend on where the first difference is.
fn same_bytes(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |acc, (x, y)| acc | (x ^ y))
            == 0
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

    #[test]
    fn joining_needs_the_password() {
        let config = SessionConfig {
            password: "joshua".into(),
            ..SessionConfig::default()
        };
        let mut session = Session::new("s", config);
        for wrong in ["", "joshu", "joshub", "joshua "] {
            assert!(session.join(PlayerInfo::new("a"), wrong).is_err());
        }
        session.join(PlayerInfo::new("a"), "joshua").unwrap();
        assert_eq!(session.player_count(), 1);

        let mut open = Session::new("s", SessionConfig::default());
        open.join(PlayerInfo::new("a"), "whatever").unwrap();
    }

    #[test]
    fn joining_as_the_host_is_an_error() {
        let mut session = Session::new("s", SessionConfig::default());
        let player = PlayerInfo::new("a").with_host(true);
        assert!(session.join(player, "").is_err());
        assert!(session.host().is_none());
    }

    #[test]
    fn ended_session_takes_no_players() {
        let mut session = Session::new("s", SessionConfig::default());
        session.state = SessionState::Ended;
        assert!(session.add_player(PlayerInfo::new("a")).is_err());
    }

    #[test]
    fn password_is_saved_but_not_sent() {
        let config = SessionConfig {
            password: "joshua".into(),
            ..SessionConfig::default()
        };
        let session = Session::new("s", config);
        let saved = serde_json::to_string(&session).unwrap();
        let loaded: Session = serde_json::from_str(&saved).unwrap();
        assert!(loaded.config.has_password());

        let sent = serde_json::to_string(&session.without_password()).unwrap();
        assert!(!sent.contains("joshua"));
    }
}
