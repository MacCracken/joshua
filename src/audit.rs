//! Audit trail — tamper-evident records of simulation runs, via libro.
//!
//! An [`AuditTrail`] is a chain of entries in which each one holds the hash of the one
//! before. It covers every frame of a run, so that it can tell later whether a
//! [`Recording`] is the original, and where it was changed if not.
//!
//! ```
//! use joshua::audit::{AuditTrail, SigningKey};
//! use joshua::{FrameRecord, Simulation, SimulationConfig};
//!
//! let mut sim = Simulation::new(SimulationConfig::new().with_max_ticks(Some(10)))?;
//! let mut trail = AuditTrail::start(sim.config(), &sim.world().snapshot(0))?;
//! sim.start()?;
//! for result in sim.run_to_completion()? {
//!     trail.record_frame(&FrameRecord::new(result, vec![]))?;
//! }
//! trail.finish()?;
//!
//! // Anyone can compute hashes. The signature shows who did it.
//! let key = SigningKey::generate()?;
//! let signature = trail.sign(&key)?;
//! assert!(trail.is_signed_by(&signature, &key.verifying_key()));
//! # Ok::<(), joshua::JoshuaError>(())
//! ```

use std::io::{BufRead, Write};

use ed25519_dalek::{Signer, Verifier};
use libro::AuditChain;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{JoshuaError, Result};
use crate::replay::{FrameRecord, Recording};
use crate::simulation::SimulationConfig;
use crate::world::WorldSnapshot;

pub use libro::{AuditEntry, EventSeverity};

const SOURCE: &str = "joshua";
const STARTED: &str = "run.started";
const FRAME: &str = "run.frame";
const FINISHED: &str = "run.finished";

/// Signs audit trails. Keep it secret: whoever has it can sign in your name.
///
/// `Debug` shows only the public key.
pub struct SigningKey(ed25519_dalek::SigningKey);

impl SigningKey {
    /// Create a random key.
    ///
    /// Returns an error if the operating system has no random numbers.
    pub fn generate() -> Result<Self> {
        let mut secret = [0; 32];
        getrandom::fill(&mut secret).map_err(audit_error)?;
        Ok(Self::from_bytes(&secret))
    }

    /// Get a key back from [`to_bytes`](Self::to_bytes).
    #[must_use]
    pub fn from_bytes(secret: &[u8; 32]) -> Self {
        Self(ed25519_dalek::SigningKey::from_bytes(secret))
    }

    /// The secret key, to store it.
    #[must_use]
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }

    /// The public key, with which others can check signatures.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        VerifyingKey(self.0.verifying_key())
    }
}

impl std::fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SigningKey")
            .field(&self.verifying_key())
            .finish_non_exhaustive()
    }
}

/// Checks signatures of audit trails. It is public.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "[u8; 32]", into = "[u8; 32]")]
pub struct VerifyingKey(ed25519_dalek::VerifyingKey);

impl TryFrom<[u8; 32]> for VerifyingKey {
    type Error = JoshuaError;

    fn try_from(bytes: [u8; 32]) -> Result<Self> {
        ed25519_dalek::VerifyingKey::from_bytes(&bytes)
            .map(Self)
            .map_err(audit_error)
    }
}

impl From<VerifyingKey> for [u8; 32] {
    fn from(key: VerifyingKey) -> Self {
        key.0.to_bytes()
    }
}

/// An Ed25519 signature of an [`AuditTrail`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TrailSignature {
    /// The [`head_hash`](AuditTrail::head_hash) that was signed.
    pub head_hash: String,
    /// The signature, 64 bytes.
    pub signature: Vec<u8>,
}

/// A tamper-evident record of a simulation run.
///
/// Frames in which nothing happened get no entry of their own, but they count: the digest
/// in each entry covers all frames up to it.
///
/// Libro gives each entry the current time and a random ID. The trail of a run therefore
/// differs from that of an identical run; only the digests are the same.
///
/// Someone who can replace the whole file can also compute new hashes for it. To rule that
/// out, [`sign`](Self::sign) the trail, or keep its [`head_hash`](Self::head_hash) elsewhere.
#[derive(Debug)]
pub struct AuditTrail {
    chain: AuditChain,
    digest: Digest,
    finished: bool,
}

impl AuditTrail {
    /// Start the trail of a run, from the state before its first tick.
    pub fn start(config: &SimulationConfig, snapshot: &WorldSnapshot) -> Result<Self> {
        Self::start_with(
            (config.seed, config.tick_rate_hz, config.time_scale),
            snapshot,
        )
    }

    fn start_with(settings: (u64, u32, f64), snapshot: &WorldSnapshot) -> Result<Self> {
        let digest = Digest::of_start(settings, snapshot)?;
        let mut chain = AuditChain::new();
        let (seed, tick_rate_hz, time_scale) = settings;
        chain.append(
            EventSeverity::Info,
            SOURCE,
            STARTED,
            json!({
                "seed": seed,
                "tick_rate_hz": tick_rate_hz,
                "time_scale": time_scale,
                "tick": snapshot.tick,
                "entities": snapshot.entities.len(),
                "digest": digest.to_hex(),
            }),
        );
        Ok(Self {
            chain,
            digest,
            finished: false,
        })
    }

    /// Create the finished trail of a recording.
    pub fn of_recording(recording: &Recording) -> Result<Self> {
        recording.validate()?;
        let mut trail = Self::start_with(settings_of(recording), &recording.initial_snapshot)?;
        for frame in &recording.frames {
            trail.record_frame(frame)?;
        }
        trail.finish()?;
        Ok(trail)
    }

    /// Record a frame. Its inputs are kept in the entry, and its events are counted.
    ///
    /// Returns an error if the trail is finished.
    pub fn record_frame(&mut self, frame: &FrameRecord) -> Result<()> {
        self.check_open()?;
        self.digest.add_frame(frame)?;
        if !(frame.inputs.is_empty() && frame.events.is_empty()) {
            self.chain.append(
                EventSeverity::Info,
                SOURCE,
                FRAME,
                json!({
                    "tick": frame.tick,
                    "frames": self.digest.frames,
                    "inputs": frame.inputs,
                    "events": frame.events.len(),
                    "digest": self.digest.to_hex(),
                }),
            );
        }
        Ok(())
    }

    /// Record anything else that should be traceable, such as a decision of a player, an
    /// administrator or a language model.
    ///
    /// `agent` is who did it. Returns an error if the trail is finished, or if `source` is
    /// `joshua`, which is kept for the entries of the run itself.
    pub fn track(
        &mut self,
        severity: EventSeverity,
        source: &str,
        action: &str,
        agent: Option<&str>,
        details: Value,
    ) -> Result<()> {
        self.check_open()?;
        if source == SOURCE {
            return Err(audit_error("the source 'joshua' is reserved"));
        }
        match agent {
            Some(agent) => self
                .chain
                .append_with_agent(severity, source, action, details, agent),
            None => self.chain.append(severity, source, action, details),
        };
        Ok(())
    }

    /// Finish the trail. Returns its head hash, which stands for everything in it.
    pub fn finish(&mut self) -> Result<String> {
        self.check_open()?;
        self.finished = true;
        let entry = self.chain.append(
            EventSeverity::Info,
            SOURCE,
            FINISHED,
            json!({ "frames": self.digest.frames, "digest": self.digest.to_hex() }),
        );
        Ok(entry.hash().to_owned())
    }

    /// All entries, oldest first.
    #[must_use]
    pub fn entries(&self) -> &[AuditEntry] {
        self.chain.entries()
    }

    /// The hash of the last entry.
    #[must_use]
    pub fn head_hash(&self) -> &str {
        self.chain.head_hash().unwrap_or_default()
    }

    /// Whether the trail is finished.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Check that no entry was changed, removed, added or moved, as far as the hashes can
    /// tell.
    ///
    /// Entries missing at the end are only noticed if the trail should be finished:
    /// [`verify_recording`](Self::verify_recording) insists on that.
    pub fn verify(&self) -> Result<()> {
        self.chain.verify().map_err(audit_error)?;
        let is_start = |e: &AuditEntry| is_own(e, STARTED);
        let starts = self.entries().iter().filter(|e| is_start(e)).count();
        let first = self.entries().first();
        if starts == 1 && first.is_some_and(|e| is_start(e) && e.prev_hash().is_empty()) {
            Ok(())
        } else {
            Err(audit_error("the beginning of the trail is missing"))
        }
    }

    /// Check that this is the trail of a recording, and that both are complete and unchanged.
    ///
    /// The error says at which tick the recording first differs from what was audited.
    pub fn verify_recording(&self, recording: &Recording) -> Result<()> {
        self.verify()?;
        recording.validate()?;
        if !self.finished {
            return Err(audit_error("the trail is not finished"));
        }

        let mut digest = Digest::of_start(settings_of(recording), &recording.initial_snapshot)?;
        let mut frames = recording.frames.iter();
        for entry in self.entries().iter().filter(|e| e.source() == SOURCE) {
            let expected_frames = entry.details()["frames"].as_u64().unwrap_or(0);
            let first_unchecked = recording.frames.get(digest.frames as usize);
            while digest.frames < expected_frames {
                let Some(frame) = frames.next() else {
                    return Err(audit_error(format!(
                        "the recording ends after {} frames, but {expected_frames} were audited",
                        digest.frames
                    )));
                };
                digest.add_frame(frame)?;
            }
            if entry.details()["digest"] != digest.to_hex() {
                return Err(match (first_unchecked, entry.details()["tick"].as_u64()) {
                    _ if entry.action() == STARTED => {
                        audit_error("the initial state or the settings of the recording differ")
                    }
                    (Some(from), Some(to)) if from.tick < to => audit_error(format!(
                        "the recording differs between tick {} and tick {to}",
                        from.tick
                    )),
                    (Some(from), _) => {
                        audit_error(format!("the recording differs from tick {} on", from.tick))
                    }
                    (None, _) => audit_error("the recording differs"),
                });
            }
        }
        match frames.next() {
            None => Ok(()),
            Some(frame) => Err(audit_error(format!(
                "the recording goes on after the audited run, at tick {}",
                frame.tick
            ))),
        }
    }

    /// Sign the trail with an Ed25519 key.
    ///
    /// Returns an error if it is not finished: the signature would not cover what comes later.
    pub fn sign(&self, key: &SigningKey) -> Result<TrailSignature> {
        if !self.finished {
            return Err(audit_error("only a finished trail can be signed"));
        }
        let head_hash = self.head_hash().to_owned();
        let signature = key.0.sign(&signed_text(&head_hash)).to_bytes().to_vec();
        Ok(TrailSignature {
            head_hash,
            signature,
        })
    }

    /// Whether the trail is unchanged since the owner of the key has signed it.
    #[must_use]
    pub fn is_signed_by(&self, signature: &TrailSignature, key: &VerifyingKey) -> bool {
        self.verify().is_ok()
            && signature.head_hash == self.head_hash()
            && ed25519_dalek::Signature::from_slice(&signature.signature)
                .is_ok_and(|s| key.0.verify(&signed_text(self.head_hash()), &s).is_ok())
    }

    /// Write the trail as JSON Lines, one entry per line.
    pub fn save(&self, writer: impl Write) -> Result<()> {
        libro::to_jsonl(self.entries(), writer).map_err(audit_error)
    }

    /// Read a trail that [`save`](Self::save) has written, and [`verify`](Self::verify) it.
    ///
    /// It cannot be continued, even if it was not finished.
    pub fn load(reader: impl BufRead) -> Result<Self> {
        let mut entries: Vec<AuditEntry> = Vec::new();
        for (number, line) in reader.lines().enumerate() {
            let line = line?;
            if !line.trim().is_empty() {
                entries.push(
                    serde_json::from_str(&line).map_err(|e| {
                        audit_error(format!("line {} of the trail: {e}", number + 1))
                    })?,
                );
            }
        }
        let trail = Self {
            finished: entries.last().is_some_and(|e| is_own(e, FINISHED)),
            chain: AuditChain::from_entries(entries),
            digest: Digest::CLOSED,
        };
        trail.verify()?;
        Ok(trail)
    }

    fn check_open(&self) -> Result<()> {
        if self.finished {
            Err(audit_error("the trail is finished"))
        } else if self.digest == Digest::CLOSED {
            Err(audit_error("a loaded trail cannot be continued"))
        } else {
            Ok(())
        }
    }
}

/// What is signed. The start keeps a signature from being taken for one of something else.
fn signed_text(head_hash: &str) -> Vec<u8> {
    format!("joshua audit trail: {head_hash}").into_bytes()
}

fn is_own(entry: &AuditEntry, action: &str) -> bool {
    entry.source() == SOURCE && entry.action() == action
}

fn settings_of(recording: &Recording) -> (u64, u32, f64) {
    let header = &recording.header;
    (header.seed, header.tick_rate_hz, header.time_scale)
}

fn audit_error(e: impl std::fmt::Display) -> JoshuaError {
    JoshuaError::AuditError(e.to_string())
}

/// The hash of a run up to some frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Digest {
    hash: [u8; 32],
    frames: u64,
}

impl Digest {
    /// Of a trail whose digest is not known.
    const CLOSED: Self = Self {
        hash: [0; 32],
        frames: u64::MAX,
    };

    fn of_start(settings: (u64, u32, f64), snapshot: &WorldSnapshot) -> Result<Self> {
        let mut digest = Self {
            hash: [0; 32],
            frames: 0,
        };
        digest.add(&(settings, snapshot))?;
        Ok(digest)
    }

    fn add_frame(&mut self, frame: &FrameRecord) -> Result<()> {
        self.add(frame)?;
        self.frames += 1;
        Ok(())
    }

    fn add(&mut self, value: &impl Serialize) -> Result<()> {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.hash);
        serde_json::to_writer(&mut hasher, value).map_err(audit_error)?;
        self.hash = hasher.finalize().into();
        Ok(())
    }

    fn to_hex(self) -> String {
        blake3::Hash::from(self.hash).to_hex().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::{InputEntry, ReplayRecorder};
    use crate::simulation::{Simulation, TickEvent};
    use crate::world::{Entity, EntityKind};

    /// 20 ticks. Something happens in every fifth.
    fn recording() -> Recording {
        let mut sim = Simulation::new(SimulationConfig::new().with_seed(5)).unwrap();
        let mut entity = Entity::new("npc", EntityKind::Npc);
        entity.id = sim.next_entity_id();
        sim.world_mut().spawn(entity);
        let mut recorder = ReplayRecorder::new(5, 60, 1.0);
        recorder.set_initial_snapshot(sim.world().snapshot(0));
        sim.start().unwrap();
        for tick in 1..=20 {
            let mut inputs = vec![];
            if tick % 5 == 0 {
                let payload = json!({ "volume": sim.rand_f64() });
                let kind = "bell".into();
                sim.emit(TickEvent::Custom { kind, payload });
                inputs.push(InputEntry::new(tick, "ring", json!({ "by": "alice" })));
            }
            recorder.record_frame(FrameRecord::new(sim.step().unwrap(), inputs));
        }
        recorder.finish().unwrap()
    }

    fn message(result: Result<()>) -> String {
        result.unwrap_err().to_string()
    }

    fn saved(trail: &AuditTrail) -> String {
        let mut bytes = Vec::new();
        trail.save(&mut bytes).unwrap();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn genuine_recording_is_accepted() {
        let recording = recording();
        let trail = AuditTrail::of_recording(&recording).unwrap();
        trail.verify_recording(&recording).unwrap();
        // Start, four frames with events, finish.
        assert_eq!(trail.entries().len(), 6);
        assert_eq!(
            trail.entries()[1].details()["inputs"][0]["payload"]["by"],
            "alice"
        );

        // Also after both went through a file.
        let json = serde_json::to_string(&recording).unwrap();
        let recording: Recording = serde_json::from_str(&json).unwrap();
        let trail = AuditTrail::load(saved(&trail).as_bytes()).unwrap();
        trail.verify_recording(&recording).unwrap();
    }

    #[test]
    fn changes_to_the_recording_are_located() {
        let original = recording();
        let trail = AuditTrail::of_recording(&original).unwrap();
        let check = |change: &dyn Fn(&mut Recording)| {
            let mut changed = original.clone();
            change(&mut changed);
            changed.header.frame_count = changed.frames.len() as u64;
            message(trail.verify_recording(&changed))
        };

        // Tick 7 has no entry. The next one that covers it is that of tick 10.
        let error = check(&|r| r.frames[6].sim_time += 1e-12);
        assert!(error.contains("between tick 6 and tick 10"), "{error}");
        let error = check(&|r| r.frames[9].inputs.clear());
        assert!(error.contains("between tick 6 and tick 10"), "{error}");
        let error = check(&|r| r.header.seed = 6);
        assert!(error.contains("initial state"), "{error}");
        let error = check(&|r| r.initial_snapshot.entities[0].position[0] = 1.0);
        assert!(error.contains("initial state"), "{error}");
        let error = check(&|r| r.frames.truncate(18));
        assert!(error.contains("ends after 18 frames"), "{error}");
        let error = check(&|r| {
            let mut frame = r.frames[0].clone();
            frame.tick = 21;
            r.frames.push(frame);
        });
        assert!(error.contains("goes on"), "{error}");
        let error = check(&|r| drop(r.frames.remove(2)));
        assert!(
            error.contains("differs between tick 1 and tick 5"),
            "{error}"
        );
    }

    #[test]
    fn changes_to_the_trail_are_noticed() {
        let trail = AuditTrail::of_recording(&recording()).unwrap();
        let text = saved(&trail);
        let lines: Vec<&str> = text.lines().collect();
        let load = |lines: &[&str]| AuditTrail::load(lines.join("\n").as_bytes());
        assert!(load(&lines).unwrap().is_finished());

        let edited = lines[1].replace("alice", "mallory");
        assert_ne!(edited, lines[1]);
        assert!(load(&[&[lines[0], &edited], &lines[2..]].concat()).is_err());
        assert!(load(&[&lines[..2], &lines[3..]].concat()).is_err()); // removed
        assert!(load(&lines[1..]).is_err()); // the start is missing
        assert!(load(&[]).is_err());
        assert!(load(&["{"]).is_err());

        // A missing end is not an error by itself, but the trail is not finished then.
        let cut = load(&lines[..4]).unwrap();
        assert!(!cut.is_finished());
        assert!(message(cut.verify_recording(&recording())).contains("not finished"));
    }

    #[test]
    fn signature_covers_the_whole_trail() {
        let trail = AuditTrail::of_recording(&recording()).unwrap();
        let key = SigningKey::generate().unwrap();
        let signature = trail.sign(&key).unwrap();
        assert!(trail.is_signed_by(&signature, &key.verifying_key()));
        let stranger = SigningKey::generate().unwrap().verifying_key();
        assert!(!trail.is_signed_by(&signature, &stranger));

        // A forged trail with hashes of its own is valid, but not signed.
        let mut other = recording();
        other.frames[4].inputs.clear();
        let forged = AuditTrail::of_recording(&other).unwrap();
        forged.verify_recording(&other).unwrap();
        assert!(!forged.is_signed_by(&signature, &key.verifying_key()));
        let mut relabeled = signature.clone();
        relabeled.head_hash = forged.head_hash().into();
        assert!(!forged.is_signed_by(&relabeled, &key.verifying_key()));
        relabeled.signature.pop();
        assert!(!forged.is_signed_by(&relabeled, &key.verifying_key()));

        // Keys and signatures can be stored.
        let key = SigningKey::from_bytes(&key.to_bytes());
        let public = serde_json::to_string(&key.verifying_key()).unwrap();
        let public: VerifyingKey = serde_json::from_str(&public).unwrap();
        let signature = serde_json::to_string(&signature).unwrap();
        let signature = serde_json::from_str(&signature).unwrap();
        assert!(trail.is_signed_by(&signature, &public));
        let secret = format!("{:?}", key.to_bytes());
        assert!(!format!("{key:?}").contains(&secret));
    }

    #[test]
    fn other_events_can_be_tracked() {
        let recording = recording();
        let snapshot = &recording.initial_snapshot;
        let mut trail = AuditTrail::start(&SimulationConfig::new().with_seed(5), snapshot).unwrap();
        for frame in &recording.frames {
            trail.record_frame(frame).unwrap();
            if frame.tick == 3 {
                let details = json!({ "player": "bob" });
                trail
                    .track(
                        EventSeverity::Security,
                        "admin",
                        "ban",
                        Some("alice"),
                        details,
                    )
                    .unwrap();
            }
        }
        let nothing = Value::Null;
        let forged = trail.track(
            EventSeverity::Info,
            "joshua",
            FINISHED,
            None,
            nothing.clone(),
        );
        assert!(forged.is_err());
        assert!(trail.sign(&SigningKey::generate().unwrap()).is_err());

        let head = trail.finish().unwrap();
        assert_eq!(trail.head_hash(), head);
        trail.verify_recording(&recording).unwrap();
        assert_eq!(trail.entries()[1].agent_id(), Some("alice"));

        // Finished is finished.
        assert!(trail.finish().is_err());
        assert!(trail.record_frame(&recording.frames[0]).is_err());
        assert!(
            trail
                .track(EventSeverity::Info, "x", "y", None, nothing)
                .is_err()
        );
    }

    #[test]
    fn loaded_unfinished_trail_cannot_be_continued() {
        let recording = recording();
        let mut trail =
            AuditTrail::start(&SimulationConfig::new(), &recording.initial_snapshot).unwrap();
        let mut loaded = AuditTrail::load(saved(&trail).as_bytes()).unwrap();
        assert!(loaded.record_frame(&recording.frames[0]).is_err());
        assert!(loaded.finish().is_err());
        assert!(trail.finish().is_ok());
    }
}
