//! Multiplayer over TCP, on top of majra.

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use majra::heartbeat::{ConcurrentHeartbeatTracker, HeartbeatConfig, Status};
use majra::ratelimit::RateLimiter;
use majra::relay::{Relay, RelayMessage};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{Notify, Semaphore, mpsc};
use tokio::time::timeout;
use tracing::{debug, info, warn};

use super::{NetMessage, PlayerId, PlayerInfo, Session, SessionState};
use crate::blocking::Blocking;
use crate::error::{JoshuaError, Result};
use crate::world::WorldSnapshot;

/// Changes when versions of joshua cannot talk to each other.
const PROTOCOL: u32 = 1;
/// The name of the server in majra's messages. Players have their ID.
const SERVER: &str = "server";
const TOPIC: &str = "joshua";

/// A player cannot send anything larger, in bytes.
const MAX_FROM_PLAYER: usize = 64 * 1024;
/// The server cannot send anything larger: a snapshot of a large world.
const MAX_FROM_SERVER: usize = 64 * 1024 * 1024;
/// Messages that a connection may be behind before it is given up.
const MAX_BEHIND: usize = 1024;
/// Messages that wait for `poll`. After that, connections are read more slowly.
const MAX_WAITING: usize = 4096;
/// Connections that have not joined yet.
const MAX_STRANGERS: usize = 32;
const JOIN_TIMEOUT: Duration = Duration::from_secs(5);

/// What is sent over the network.
#[derive(Debug, Serialize, Deserialize)]
enum Wire {
    /// The first message of a player.
    Hello {
        protocol: u32,
        name: String,
        password: String,
        #[serde(default)]
        metadata: HashMap<String, Value>,
    },
    /// The answer, if the player may join.
    Welcome {
        player_id: PlayerId,
        session: Session,
    },
    /// The answer, if not.
    Rejected {
        reason: String,
    },
    /// Nothing new, but still there.
    Alive,
    Game(NetMessage),
}

/// Settings of a [`GameServer`] and a [`GameClient`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NetConfig {
    /// How often to send a sign of life, in milliseconds.
    pub alive_every_ms: u64,
    /// After how long without one the other side is taken for gone, in milliseconds.
    pub timeout_ms: u64,
    /// Messages per second that a player may send over a longer time.
    pub messages_per_second: f64,
    /// Messages that a player may send at once.
    pub burst: usize,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            alive_every_ms: 1_000,
            timeout_ms: 10_000,
            messages_per_second: 120.0,
            burst: 240,
        }
    }
}

/// Something that has happened on a [`GameServer`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ServerEvent {
    /// A player has joined. The others were told.
    Joined {
        /// The player.
        player: PlayerInfo,
    },
    /// A player has left. The others were told.
    Left {
        /// The player.
        player: PlayerInfo,
        /// Why.
        reason: String,
    },
    /// A player has sent a [`NetMessage::Chat`] or [`NetMessage::PlayerInput`]. Those are the
    /// only messages that are accepted from players, and `from` is sure to be the sender.
    Message {
        /// The message.
        message: NetMessage,
    },
}

/// State that is shared with the connections.
struct Shared {
    session: Mutex<Session>,
    relay: Relay,
    alive: ConcurrentHeartbeatTracker,
    limiter: RateLimiter,
    kicks: Mutex<HashMap<PlayerId, (Arc<Notify>, String)>>,
    events: mpsc::Sender<ServerEvent>,
    config: NetConfig,
}

impl Shared {
    fn session(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn kicks(&self) -> MutexGuard<'_, HashMap<PlayerId, (Arc<Notify>, String)>> {
        self.kicks.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Hosts a [`Session`] over TCP.
///
/// The server decides who is in the session: it gives players their IDs, checks the password
/// and passes on what they say. It works in the background. Call [`poll`](Self::poll) in every
/// tick to learn what has happened.
///
/// Players who send too much, fall too far behind or do not answer any more are disconnected.
///
/// **The connection is not encrypted.** Anyone on the way can read everything, including the
/// password. Use it in networks that you trust, or through a VPN.
///
/// ```no_run
/// # use joshua::multiplayer::*;
/// # use joshua::{Simulation, SimulationConfig};
/// # let mut sim = Simulation::with_defaults()?;
/// let session = Session::new("arena", SessionConfig::default());
/// let mut server = GameServer::bind("0.0.0.0:7777", session, NetConfig::default())?;
/// loop {
///     for event in server.poll() {
///         // Spawn players, apply their inputs ...
///     }
///     sim.step()?;
///     if sim.tick_count() % 3 == 0 {
///         server.sync(&sim.world().snapshot(sim.tick_count()))?;
///     }
/// }
/// # Ok::<(), joshua::JoshuaError>(())
/// ```
pub struct GameServer {
    shared: Arc<Shared>,
    events: mpsc::Receiver<ServerEvent>,
    address: SocketAddr,
    /// Last: the connections use the rest.
    _blocking: Blocking,
}

impl std::fmt::Debug for GameServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameServer")
            .field("address", &self.address)
            .field("session", &*self.shared.session())
            .finish_non_exhaustive()
    }
}

impl GameServer {
    /// Listen on an address. Port 0 picks a free one, see [`address`](Self::address).
    pub fn bind(address: impl ToSocketAddrs, session: Session, config: NetConfig) -> Result<Self> {
        check_config(&config)?;
        let listener = std::net::TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let (sender, events) = mpsc::channel(MAX_WAITING);
        let shared = Arc::new(Shared {
            session: Mutex::new(session),
            relay: Relay::with_capacity(SERVER, MAX_BEHIND),
            alive: ConcurrentHeartbeatTracker::new(HeartbeatConfig {
                suspect_after: Duration::from_millis(config.timeout_ms / 2),
                offline_after: Duration::from_millis(config.timeout_ms),
                eviction_policy: None,
            }),
            limiter: RateLimiter::new(config.messages_per_second, config.burst),
            kicks: Mutex::new(HashMap::new()),
            events: sender,
            config,
        });
        let blocking = Blocking::new()?;
        let accepting = shared.clone();
        let listener = blocking.run(async { TcpListener::from_std(listener) })?;
        blocking.spawn(accept(listener, accepting));
        info!(%address, "game server started");
        Ok(Self {
            shared,
            events,
            address,
            _blocking: blocking,
        })
    }

    /// The address that the server listens on.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// A copy of the session as it is now, with the password.
    #[must_use]
    pub fn session(&self) -> Session {
        self.shared.session().clone()
    }

    /// What has happened since the last call. Does not wait.
    pub fn poll(&mut self) -> Vec<ServerEvent> {
        for (id, status) in self.shared.alive.update_statuses() {
            if status == Status::Offline
                && let Ok(id) = id.parse().map(PlayerId)
            {
                self.kick(id, "no sign of life");
            }
        }
        std::iter::from_fn(|| self.events.try_recv().ok()).collect()
    }

    /// Send a message to all players.
    pub fn broadcast(&self, message: &NetMessage) -> Result<()> {
        self.send("", message)
    }

    /// Send a message to one player. Does nothing if they are not in the session.
    pub fn send_to(&self, player: PlayerId, message: &NetMessage) -> Result<()> {
        self.send(&player.to_string(), message)
    }

    fn send(&self, to: &str, message: &NetMessage) -> Result<()> {
        send(
            &self.shared.relay,
            to,
            Wire::Game(message.clone()),
            MAX_FROM_SERVER,
        )
    }

    /// Send the state of the world to all players, who read it with
    /// [`NetMessage::snapshot`].
    pub fn sync(&self, snapshot: &WorldSnapshot) -> Result<()> {
        self.broadcast(&NetMessage::state_sync(snapshot)?)
    }

    /// Change the state of the session, and tell all players.
    ///
    /// Nobody can join a session that has ended.
    pub fn set_state(&self, new_state: SessionState) -> Result<()> {
        self.shared.session().state = new_state;
        self.broadcast(&NetMessage::SessionStateChange { new_state })
    }

    /// Set which entity a player controls.
    pub fn set_entity(&self, player: PlayerId, entity: Option<crate::world::EntityId>) {
        if let Some(player) = self.shared.session().players.get_mut(&player) {
            player.entity_id = entity;
        }
    }

    /// Disconnect a player.
    pub fn kick(&self, player: PlayerId, reason: &str) {
        if let Some((notify, why)) = self.shared.kicks().get_mut(&player) {
            reason.clone_into(why);
            notify.notify_one();
        }
    }
}

async fn accept(listener: TcpListener, shared: Arc<Shared>) {
    let strangers = Arc::new(Semaphore::new(MAX_STRANGERS));
    loop {
        // Everybody else waits in the queue of the operating system.
        let Ok(place) = strangers.clone().acquire_owned().await else {
            return;
        };
        match listener.accept().await {
            Ok((stream, address)) => {
                let shared = shared.clone();
                tokio::spawn(async move {
                    let joined = timeout(JOIN_TIMEOUT, admit(stream, &shared)).await;
                    drop(place);
                    match joined {
                        Ok(Ok(connection)) => serve(connection, &shared).await,
                        Ok(Err(e)) => debug!(%address, "did not join: {e}"),
                        Err(_) => debug!(%address, "did not join in time"),
                    }
                });
            }
            Err(e) => {
                warn!("cannot accept connections: {e}");
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
}

/// The connection of a player who has joined.
struct Connection {
    stream: TcpStream,
    player: PlayerInfo,
    /// Subscribed before the player was added, so that nothing is missed.
    outgoing: tokio::sync::broadcast::Receiver<majra::relay::IncomingMessage>,
    kicked: Arc<Notify>,
}

/// Let a player join, or say why not.
async fn admit(mut stream: TcpStream, shared: &Shared) -> Result<Connection> {
    stream.set_nodelay(true)?;
    let hello = read(&mut stream, MAX_FROM_PLAYER).await?;
    let result = match serde_json::from_value(hello.payload) {
        Ok(Wire::Hello {
            protocol: PROTOCOL,
            name,
            password,
            metadata,
        }) => {
            let mut player = PlayerInfo::new(name.chars().take(64).collect::<String>());
            player.metadata = metadata;
            let outgoing = shared.relay.subscribe();
            let mut session = shared.session();
            session
                .join(player.clone(), &password)
                .map(|()| (player, session.without_password(), outgoing))
        }
        Ok(Wire::Hello { protocol, .. }) => Err(net_error(format!(
            "the server has protocol version {PROTOCOL}, not {protocol}"
        ))),
        _ => return Err(net_error("not a player")),
    };
    let (player, session, outgoing) = match result {
        Ok(joined) => joined,
        Err(e) => {
            // Makes guessing passwords slow.
            tokio::time::sleep(Duration::from_millis(500)).await;
            let reason = e.to_string();
            let answer = message(SERVER, "", 0, &Wire::Rejected { reason })?;
            write(&mut stream, &answer, MAX_FROM_SERVER).await?;
            return Err(e);
        }
    };
    let kicked = Arc::new(Notify::new());
    let kick = (kicked.clone(), String::new());
    shared.kicks().insert(player.id, kick);
    shared.alive.register(player.id.to_string(), Value::Null);

    let welcome = Wire::Welcome {
        player_id: player.id,
        session,
    };
    let sent = match message(SERVER, "", 0, &welcome) {
        Ok(welcome) => write(&mut stream, &welcome, MAX_FROM_SERVER).await,
        Err(e) => Err(e),
    };
    if let Err(e) = sent {
        remove(shared, player.id);
        return Err(e);
    }
    Ok(Connection {
        stream,
        player,
        outgoing,
        kicked,
    })
}

fn remove(shared: &Shared, id: PlayerId) -> Option<PlayerInfo> {
    shared.alive.deregister(&id.to_string());
    shared.kicks().remove(&id);
    shared.session().remove_player(id)
}

async fn serve(connection: Connection, shared: &Shared) {
    let Connection {
        stream,
        player,
        mut outgoing,
        kicked,
    } = connection;
    let id = player.id;
    info!(player = %id, name = %player.name, "player joined");
    let joined = ServerEvent::Joined {
        player: player.clone(),
    };
    let news = NetMessage::PlayerJoined {
        player: player.clone(),
    };
    let _ = shared.events.send(joined).await;
    let _ = send(&shared.relay, "", Wire::Game(news), MAX_FROM_SERVER);

    let (mut reader, mut writer) = stream.into_split();
    let node = id.to_string();
    let reason = tokio::select! {
        e = receive_from(&mut reader, id, shared) => e,
        e = pass_on(&mut outgoing, &mut writer, &node, &shared.config) => e,
        () = kicked.notified() => net_error(
            shared.kicks().get(&id).map_or_else(String::new, |(_, why)| why.clone()),
        ),
    };

    let player = remove(shared, id).unwrap_or(player);
    info!(player = %id, name = %player.name, "player left: {reason}");
    let news = NetMessage::PlayerLeft { player_id: id };
    let _ = send(&shared.relay, "", Wire::Game(news), MAX_FROM_SERVER);
    let reason = reason.to_string();
    let _ = shared
        .events
        .send(ServerEvent::Left { player, reason })
        .await;
}

/// Read what a player sends, until something is wrong.
async fn receive_from(
    reader: &mut (impl AsyncRead + Unpin),
    id: PlayerId,
    shared: &Shared,
) -> JoshuaError {
    let node = id.to_string();
    loop {
        let incoming = match read(reader, MAX_FROM_PLAYER).await {
            Ok(incoming) => incoming,
            Err(e) => return e,
        };
        let _ = shared.alive.heartbeat(&node); // false after it was removed
        if !shared.limiter.check(&node) {
            return net_error("sends too much");
        }
        // Everything that arrives here is from this player, whatever it says.
        let game = match serde_json::from_value(incoming.payload) {
            Ok(Wire::Alive) => continue,
            Ok(Wire::Game(NetMessage::Chat { message, .. })) => {
                NetMessage::Chat { from: id, message }
            }
            Ok(Wire::Game(NetMessage::PlayerInput { tick, payload, .. })) => {
                NetMessage::PlayerInput {
                    from: id,
                    tick,
                    payload,
                }
            }
            Ok(_) => return net_error("sends what only the server may send"),
            Err(e) => return net_error(format!("sends something invalid: {e}")),
        };
        if matches!(game, NetMessage::Chat { .. })
            && let Err(e) = send(&shared.relay, "", Wire::Game(game.clone()), MAX_FROM_SERVER)
        {
            return e;
        }
        let event = ServerEvent::Message { message: game };
        if shared.events.send(event).await.is_err() {
            return net_error("the server has stopped");
        }
    }
}

/// Write what is sent through a relay to a connection, and signs of life in between.
async fn pass_on(
    outgoing: &mut tokio::sync::broadcast::Receiver<majra::relay::IncomingMessage>,
    writer: &mut (impl AsyncWrite + Unpin),
    to: &str,
    config: &NetConfig,
) -> JoshuaError {
    let every = Duration::from_millis(config.alive_every_ms);
    loop {
        let next = match timeout(every, outgoing.recv()).await {
            Ok(Ok(next)) if next.is_broadcast || next.message.to == to => next.message,
            Ok(Ok(_)) => continue,
            Ok(Err(RecvError::Lagged(_))) => return net_error("too far behind"),
            Ok(Err(RecvError::Closed)) => return net_error("closed"),
            Err(_) => match message("", "", 0, &Wire::Alive) {
                Ok(alive) => alive,
                Err(e) => return e,
            },
        };
        let limit = Duration::from_millis(config.timeout_ms);
        match timeout(limit, write(writer, &next, MAX_FROM_SERVER)).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return e,
            Err(_) => return net_error("does not read what it is sent"),
        }
    }
}

/// A player's connection to a [`GameServer`].
///
/// It works in the background. Call [`poll`](Self::poll) in every frame to get the messages of
/// the server. The connection is not encrypted, see [`GameServer`].
pub struct GameClient {
    player_id: PlayerId,
    session: Session,
    relay: Arc<Relay>,
    incoming: mpsc::Receiver<NetMessage>,
    closed: Arc<Mutex<Option<String>>>,
    _blocking: Blocking,
}

impl std::fmt::Debug for GameClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameClient")
            .field("player_id", &self.player_id)
            .field("session", &self.session)
            .finish_non_exhaustive()
    }
}

impl GameClient {
    /// Join the session of a server. Waits for the answer, up to 5 seconds.
    ///
    /// Only the name and metadata of `player` count: the server decides on the rest. Returns an
    /// error with the reason if the server does not let the player in.
    pub fn connect(
        address: impl ToSocketAddrs,
        player: &PlayerInfo,
        password: &str,
        config: NetConfig,
    ) -> Result<Self> {
        check_config(&config)?;
        let addresses: Vec<SocketAddr> = address.to_socket_addrs()?.collect();
        let hello = Wire::Hello {
            protocol: PROTOCOL,
            name: player.name.clone(),
            password: password.to_owned(),
            metadata: player.metadata.clone(),
        };
        let hello = message("", SERVER, 0, &hello)?;
        let blocking = Blocking::new()?;
        let joining = async {
            let mut stream = TcpStream::connect(&addresses[..]).await?;
            stream.set_nodelay(true)?;
            write(&mut stream, &hello, MAX_FROM_PLAYER).await?;
            let answer = read(&mut stream, MAX_FROM_SERVER).await?;
            match serde_json::from_value(answer.payload) {
                Ok(Wire::Welcome { player_id, session }) => Ok((stream, player_id, session)),
                Ok(Wire::Rejected { reason }) => Err(net_error(reason)),
                _ => Err(net_error("the server gives no valid answer")),
            }
        };
        let (stream, player_id, session) = blocking
            .run(async { timeout(JOIN_TIMEOUT, joining).await })
            .map_err(|_| net_error("the server does not answer"))??;

        let relay = Arc::new(Relay::with_capacity(player_id.to_string(), MAX_BEHIND));
        let (sender, incoming) = mpsc::channel(MAX_WAITING);
        let closed = Arc::new(Mutex::new(None));
        // Before `connect` returns, so that nothing sent after it is missed.
        let outgoing = relay.subscribe();
        blocking.spawn(play(
            stream,
            relay.clone(),
            outgoing,
            sender,
            closed.clone(),
            config,
        ));
        Ok(Self {
            player_id,
            session,
            relay,
            incoming,
            closed,
            _blocking: blocking,
        })
    }

    /// The ID that the server has given to this player.
    #[must_use]
    pub fn player_id(&self) -> PlayerId {
        self.player_id
    }

    /// The session, as of the last [`poll`](Self::poll).
    #[must_use]
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Why the connection has ended. `None` if it has not.
    #[must_use]
    pub fn closed(&self) -> Option<String> {
        self.closed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Messages of the server since the last call, in the order in which they were sent. Does
    /// not wait. Also keeps [`session`](Self::session) up to date.
    pub fn poll(&mut self) -> Vec<NetMessage> {
        let messages: Vec<_> = std::iter::from_fn(|| self.incoming.try_recv().ok()).collect();
        for message in &messages {
            match message {
                NetMessage::PlayerJoined { player } => {
                    self.session.players.insert(player.id, player.clone());
                }
                NetMessage::PlayerLeft { player_id } => {
                    self.session.players.remove(player_id);
                }
                NetMessage::SessionStateChange { new_state } => self.session.state = *new_state,
                _ => {}
            }
        }
        messages
    }

    /// Say something to everyone. It comes back from the server like what others say.
    pub fn chat(&self, message: impl Into<String>) -> Result<()> {
        self.send(NetMessage::Chat {
            from: self.player_id,
            message: message.into(),
        })
    }

    /// Send the input of this player for a tick.
    pub fn send_input(&self, tick: u64, payload: Value) -> Result<()> {
        self.send(NetMessage::PlayerInput {
            from: self.player_id,
            tick,
            payload,
        })
    }

    fn send(&self, message: NetMessage) -> Result<()> {
        if let Some(reason) = self.closed() {
            return Err(net_error(reason));
        }
        send(&self.relay, SERVER, Wire::Game(message), MAX_FROM_PLAYER)
    }
}

async fn play(
    stream: TcpStream,
    relay: Arc<Relay>,
    mut outgoing: tokio::sync::broadcast::Receiver<majra::relay::IncomingMessage>,
    messages: mpsc::Sender<NetMessage>,
    closed: Arc<Mutex<Option<String>>>,
    config: NetConfig,
) {
    let (mut reader, mut writer) = stream.into_split();
    let receive = async {
        let limit = Duration::from_millis(config.timeout_ms);
        // Majra's relay numbers messages per sender. It drops what comes twice.
        let received = Relay::new(relay.node_id());
        loop {
            let incoming = match timeout(limit, read(&mut reader, MAX_FROM_SERVER)).await {
                Ok(Ok(incoming)) => incoming,
                Ok(Err(e)) => return e,
                Err(_) => return net_error("the server does not answer any more"),
            };
            if incoming.seq == 0 {
                continue; // a sign of life
            }
            let Some(incoming) = received.receive(incoming) else {
                continue;
            };
            match serde_json::from_value(incoming.message.payload) {
                Ok(Wire::Game(message)) => {
                    if messages.send(message).await.is_err() {
                        return net_error("closed");
                    }
                }
                _ => return net_error("the server sends something invalid"),
            }
        }
    };
    let reason = tokio::select! {
        e = receive => e,
        e = pass_on(&mut outgoing, &mut writer, SERVER, &config) => e,
    };
    debug!("connection closed: {reason}");
    *closed.lock().unwrap_or_else(PoisonError::into_inner) = Some(reason.to_string());
}

fn net_error(e: impl std::fmt::Display) -> JoshuaError {
    JoshuaError::NetworkError(e.to_string())
}

fn check_config(config: &NetConfig) -> Result<()> {
    let usable = config.alive_every_ms > 0
        && config.timeout_ms > config.alive_every_ms
        && config.messages_per_second > 0.0
        && config.burst > 0;
    if usable {
        Ok(())
    } else {
        Err(JoshuaError::InvalidParameter(format!(
            "unusable network settings: {config:?}"
        )))
    }
}

/// Hand a message to a relay, from which the connections take it.
fn send(relay: &Relay, to: &str, wire: Wire, max: usize) -> Result<()> {
    let payload = serde_json::to_value(wire).map_err(net_error)?;
    // Better here than as the end of the connection.
    let mut size = Counter(0);
    serde_json::to_writer(&mut size, &payload).map_err(net_error)?;
    if size.0 + 512 > max {
        return Err(net_error(format!(
            "a message of {} bytes is too large",
            size.0
        )));
    }
    relay.send(to, TOPIC, payload);
    Ok(())
}

struct Counter(usize);

impl io::Write for Counter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0 += data.len();
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A message that does not go through a relay.
fn message(from: &str, to: &str, seq: u64, wire: &Wire) -> Result<RelayMessage> {
    Ok(RelayMessage {
        seq,
        from: from.to_owned(),
        to: to.to_owned(),
        topic: TOPIC.to_owned(),
        payload: serde_json::to_value(wire).map_err(net_error)?,
        timestamp: std::time::SystemTime::now().into(),
        correlation_id: None,
        is_reply: false,
    })
}

/// Write a message as JSON, after its length in 4 bytes.
async fn write(
    writer: &mut (impl AsyncWrite + Unpin),
    message: &RelayMessage,
    max: usize,
) -> Result<()> {
    let mut data = vec![0; 4];
    serde_json::to_writer(&mut data, message).map_err(net_error)?;
    let length = data.len() - 4;
    if length > max {
        return Err(net_error(format!(
            "a message of {length} bytes is too large"
        )));
    }
    data[..4].copy_from_slice(&(length as u32).to_be_bytes());
    writer.write_all(&data).await?;
    Ok(())
}

async fn read(reader: &mut (impl AsyncRead + Unpin), max: usize) -> Result<RelayMessage> {
    let length = reader.read_u32().await.map_err(|e| match e.kind() {
        io::ErrorKind::UnexpectedEof => net_error("the connection was closed"),
        _ => net_error(e),
    })? as usize;
    if length > max {
        return Err(net_error(format!(
            "a message of {length} bytes is too large"
        )));
    }
    // Do not trust the length with the memory: grow as the data arrives.
    let mut data = Vec::with_capacity(length.min(64 * 1024));
    reader.take(length as u64).read_to_end(&mut data).await?;
    if data.len() < length {
        return Err(net_error("the connection was closed"));
    }
    serde_json::from_slice(&data).map_err(net_error)
}

#[cfg(test)]
mod tests;
