use std::io::{Read, Write};
use std::time::Instant;

use serde_json::json;

use super::*;
use crate::multiplayer::SessionConfig;
use crate::world::{Entity, EntityKind, World};

fn server_with(config: SessionConfig, net: NetConfig) -> GameServer {
    GameServer::bind("127.0.0.1:0", Session::new("arena", config), net).unwrap()
}

fn server() -> GameServer {
    server_with(SessionConfig::default(), NetConfig::default())
}

fn join(server: &GameServer, name: &str) -> GameClient {
    let player = PlayerInfo::new(name);
    GameClient::connect(server.address(), &player, "", NetConfig::default()).unwrap()
}

/// Wait until `poll` has returned something that is looked for. Returns all until then.
fn wait<T>(mut poll: impl FnMut() -> Vec<T>, done: impl Fn(&T) -> bool) -> Vec<T> {
    let start = Instant::now();
    let mut all = Vec::new();
    while !all.iter().any(&done) {
        assert!(start.elapsed() < Duration::from_secs(10), "nothing came");
        std::thread::sleep(Duration::from_millis(2));
        all.extend(poll());
    }
    all
}

fn left(event: &ServerEvent) -> bool {
    matches!(event, ServerEvent::Left { .. })
}

fn reason_of(events: &[ServerEvent]) -> String {
    let reasons = events.iter().filter_map(|event| match event {
        ServerEvent::Left { reason, .. } => Some(reason.clone()),
        _ => None,
    });
    reasons.collect()
}

#[test]
fn players_join_talk_and_leave() {
    let mut server = server();
    let mut alice = join(&server, "alice");
    let mut bob = join(&server, "bob");
    assert_eq!(bob.session().player_count(), 2);
    assert_eq!(
        bob.session().get_player(alice.player_id()).unwrap().name,
        "alice"
    );

    // Those who are there hear of those who come.
    let is_bob = |m: &NetMessage| matches!(m, NetMessage::PlayerJoined { player } if player.id == bob.player_id());
    wait(|| alice.poll(), is_bob);
    assert_eq!(alice.session().player_count(), 2);

    alice.chat("Shall we play a game?").unwrap();
    alice.send_input(7, json!({ "jump": true })).unwrap();
    let heard = wait(|| bob.poll(), |m| matches!(m, NetMessage::Chat { .. }));
    assert!(heard.iter().any(|m| matches!(
        m,
        NetMessage::Chat { from, message }
            if *from == alice.player_id() && message == "Shall we play a game?"
    )));
    let events = wait(
        || server.poll(),
        |e| {
            matches!(
                e,
                ServerEvent::Message {
                    message: NetMessage::PlayerInput { .. }
                }
            )
        },
    );
    let ServerEvent::Message {
        message:
            NetMessage::PlayerInput {
                from,
                tick,
                payload,
            },
    } = events.last().unwrap()
    else {
        panic!("{events:?}");
    };
    assert_eq!((*from, *tick), (alice.player_id(), 7));
    assert_eq!(payload, &json!({ "jump": true }));

    drop(alice);
    let events = wait(|| server.poll(), left);
    assert_eq!(
        reason_of(&events),
        "network error: the connection was closed"
    );
    assert_eq!(server.session().player_count(), 1);
    wait(
        || bob.poll(),
        |m| matches!(m, NetMessage::PlayerLeft { .. }),
    );
    assert_eq!(bob.session().player_count(), 1);
}

#[test]
fn password_and_places_are_checked() {
    let config = SessionConfig {
        password: "joshua".into(),
        max_players: 1,
        ..SessionConfig::default()
    };
    let server = server_with(config, NetConfig::default());
    let connect = |server: &GameServer, password: &str| {
        let player = PlayerInfo::new("david").with_host(true);
        GameClient::connect(server.address(), &player, password, NetConfig::default())
    };
    let error = connect(&server, "pencil").unwrap_err().to_string();
    assert!(error.contains("wrong password"), "{error}");

    let client = connect(&server, "joshua").unwrap();
    // The server does not give away the password, and nobody makes themselves the host.
    assert!(!client.session().config.has_password());
    assert!(client.session().host().is_none());

    let error = connect(&server, "joshua").unwrap_err().to_string();
    assert!(error.contains("full"), "{error}");
}

#[test]
fn world_is_synchronized() {
    let server = server();
    let mut client = join(&server, "alice");
    let mut world = World::new();
    for i in 0..500 {
        let mut entity = Entity::new(format!("entity_{i}"), EntityKind::Prop);
        entity.position = [i as f64 / 3.0, 0.1, 0.2];
        world.spawn(entity);
    }
    server.sync(&world.snapshot(42)).unwrap();
    server.set_state(SessionState::InGame).unwrap();
    let messages = wait(
        || client.poll(),
        |m| matches!(m, NetMessage::SessionStateChange { .. }),
    );
    let snapshot = messages
        .iter()
        .find_map(NetMessage::snapshot)
        .unwrap()
        .unwrap();
    assert_eq!(snapshot.tick, 42);
    let mut copy = World::new();
    copy.restore(&snapshot);
    assert_eq!(
        serde_json::to_string(&copy).unwrap(),
        serde_json::to_string(&world).unwrap()
    );
    assert_eq!(client.session().state, SessionState::InGame);
}

#[test]
fn messages_to_one_player_reach_only_that_one() {
    let server = server();
    let mut alice = join(&server, "alice");
    let mut bob = join(&server, "bob");
    let whisper = |message: &str| NetMessage::Chat {
        from: PlayerId::new(),
        message: message.into(),
    };
    server
        .send_to(alice.player_id(), &whisper("secret"))
        .unwrap();
    server.broadcast(&whisper("public")).unwrap();
    let texts = |messages: Vec<NetMessage>| -> Vec<String> {
        let texts = messages.into_iter().filter_map(|m| match m {
            NetMessage::Chat { message, .. } => Some(message),
            _ => None,
        });
        texts.collect()
    };
    let public =
        |m: &NetMessage| matches!(m, NetMessage::Chat { message, .. } if message == "public");
    assert_eq!(texts(wait(|| alice.poll(), public)), ["secret", "public"]);
    assert_eq!(texts(wait(|| bob.poll(), public)), ["public"]);
}

/// A player who does not keep to the rules.
struct Cheater(std::net::TcpStream);

impl Cheater {
    fn connect(server: &GameServer) -> Self {
        let stream = std::net::TcpStream::connect(server.address()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        Self(stream)
    }

    fn join(server: &GameServer) -> Self {
        let mut cheater = Self::connect(server);
        cheater.send(&Wire::Hello {
            protocol: PROTOCOL,
            name: "cheater".into(),
            password: String::new(),
            metadata: HashMap::new(),
        });
        let answer = cheater.receive();
        assert!(answer["payload"]["Welcome"].is_object(), "{answer}");
        cheater
    }

    fn send(&mut self, wire: &Wire) {
        let message = message("server", "server", 1, wire).unwrap();
        self.send_raw(&serde_json::to_vec(&message).unwrap());
    }

    fn send_raw(&mut self, data: &[u8]) {
        let _ = self.0.write_all(&(data.len() as u32).to_be_bytes());
        let _ = self.0.write_all(data);
    }

    fn receive(&mut self) -> Value {
        let mut length = [0; 4];
        self.0.read_exact(&mut length).unwrap();
        let mut data = vec![0; u32::from_be_bytes(length) as usize];
        self.0.read_exact(&mut data).unwrap();
        serde_json::from_slice(&data).unwrap()
    }
}

#[test]
fn players_cannot_speak_for_others() {
    let mut server = server();
    let alice = join(&server, "alice");
    let mut cheater = Cheater::join(&server);
    cheater.send(&Wire::Game(NetMessage::Chat {
        from: alice.player_id(),
        message: "I give up".into(),
    }));
    let events = wait(
        || server.poll(),
        |e| matches!(e, ServerEvent::Message { .. }),
    );
    let ServerEvent::Message {
        message: NetMessage::Chat { from, .. },
    } = events.last().unwrap()
    else {
        panic!("{events:?}");
    };
    assert_ne!(*from, alice.player_id());

    cheater.send(&Wire::Game(NetMessage::PlayerLeft {
        player_id: alice.player_id(),
    }));
    let events = wait(|| server.poll(), left);
    assert!(reason_of(&events).contains("only the server"), "{events:?}");
    assert_eq!(server.session().player_count(), 1);
}

#[test]
fn garbage_and_floods_end_the_connection() {
    let mut server = server();
    type Act = fn(&mut Cheater);
    let cases: [(&str, Act); 4] = [
        ("key must be a string", |c| c.send_raw(b"{oops")),
        ("too large", |c| {
            let _ = c.0.write_all(&u32::MAX.to_be_bytes());
        }),
        ("invalid", |c| {
            let mut m = message("", "", 1, &Wire::Alive).unwrap();
            m.payload = json!({ "Unknown": 1 });
            c.send_raw(&serde_json::to_vec(&m).unwrap());
        }),
        ("too much", |c| {
            for _ in 0..1000 {
                c.send(&Wire::Alive);
            }
        }),
    ];
    for (expected, act) in cases {
        let mut cheater = Cheater::join(&server);
        act(&mut cheater);
        let events = wait(|| server.poll(), left);
        assert!(
            reason_of(&events).contains(expected),
            "{expected}: {events:?}"
        );
    }
    // Who does not even say hello properly does not get in, and the server goes on.
    Cheater::connect(&server).send_raw(b"GET / HTTP/1.1\r\n\r\n");
    Cheater::connect(&server).send(&Wire::Alive);
    drop(join(&server, "alice"));
}

#[test]
fn other_protocol_versions_are_told_so() {
    let server = server();
    let mut old = Cheater::connect(&server);
    old.send(&Wire::Hello {
        protocol: 99,
        name: "old".into(),
        password: String::new(),
        metadata: HashMap::new(),
    });
    let answer = old.receive()["payload"]["Rejected"]["reason"].to_string();
    assert!(answer.contains("version 1, not 99"), "{answer}");
}

#[test]
fn silent_players_are_removed() {
    let net = NetConfig {
        alive_every_ms: 50,
        timeout_ms: 400,
        ..NetConfig::default()
    };
    let mut server = server_with(SessionConfig::default(), net.clone());
    let player = PlayerInfo::new("alice");
    let mut alice = GameClient::connect(server.address(), &player, "", net).unwrap();
    let _silent = Cheater::join(&server);
    let events = wait(|| server.poll(), left);
    assert!(reason_of(&events).contains("no sign of life"), "{events:?}");

    // A client sends signs of life by itself.
    std::thread::sleep(Duration::from_millis(600));
    assert!(!server.poll().iter().any(left));
    assert_eq!(alice.closed(), None);

    // And notices when the server is gone.
    drop(server);
    let start = Instant::now();
    while alice.closed().is_none() {
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(alice.chat("Hello?").is_err());
    alice.poll();
}

#[test]
fn kicked_player_is_out() {
    let mut server = server();
    let alice = join(&server, "alice");
    server.kick(alice.player_id(), "cheating");
    let events = wait(|| server.poll(), left);
    assert!(reason_of(&events).contains("cheating"));
    assert_eq!(server.session().player_count(), 0);
}

#[test]
fn unusable_messages_and_settings_are_refused() {
    let server = server();
    let client = join(&server, "alice");
    assert!(client.chat("x".repeat(MAX_FROM_PLAYER)).is_err());
    assert_eq!(client.closed(), None);

    let change: [fn(&mut NetConfig); 4] = [
        |c| c.alive_every_ms = 0,
        |c| c.timeout_ms = 1000,
        |c| c.messages_per_second = f64::NAN,
        |c| c.burst = 0,
    ];
    for change in change {
        let mut config = NetConfig::default();
        change(&mut config);
        let session = Session::new("x", SessionConfig::default());
        assert!(GameServer::bind("127.0.0.1:0", session, config).is_err());
    }
    // Nobody listens on a port that was just free.
    let address = server.address();
    drop((client, server));
    let player = PlayerInfo::new("late");
    assert!(GameClient::connect(address, &player, "", NetConfig::default()).is_err());
}
