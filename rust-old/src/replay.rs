//! Deterministic replay — frame recording, playback, seed management, input logs.
//!
//! The replay system records world snapshots and input events at each tick, allowing
//! exact playback of a simulation. Seed verification ensures determinism.

use serde::{Deserialize, Serialize};
use tracing::{debug, trace};

use crate::error::{JoshuaError, Result};
use crate::simulation::{TickEvent, TickResult};
use crate::world::WorldSnapshot;

// ---------------------------------------------------------------------------
// InputEntry
// ---------------------------------------------------------------------------

/// A single input event at a specific tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InputEntry {
    /// The tick this input was applied.
    pub tick: u64,
    /// Kind of input (e.g., "player_move", "spawn", "command").
    pub kind: String,
    /// Serialized payload.
    pub payload: serde_json::Value,
}

impl InputEntry {
    /// Create an input for a tick.
    #[must_use]
    pub fn new(tick: u64, kind: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            tick,
            kind: kind.into(),
            payload,
        }
    }
}

// ---------------------------------------------------------------------------
// FrameRecord
// ---------------------------------------------------------------------------

/// A recorded frame — one tick's worth of data.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FrameRecord {
    /// Tick number.
    pub tick: u64,
    /// Simulation time at this tick.
    pub sim_time: f64,
    /// Inputs applied this tick.
    pub inputs: Vec<InputEntry>,
    /// Events that occurred this tick.
    pub events: Vec<TickEvent>,
}

impl FrameRecord {
    /// Create a frame from the result of a simulation tick and the inputs applied in it.
    #[must_use]
    pub fn new(result: TickResult, inputs: Vec<InputEntry>) -> Self {
        Self {
            tick: result.tick,
            sim_time: result.sim_time,
            inputs,
            events: result.events,
        }
    }
}

// ---------------------------------------------------------------------------
// ReplayHeader
// ---------------------------------------------------------------------------

/// The version of the replay format that this crate writes, and the only one it reads.
pub const REPLAY_VERSION: u32 = 1;

/// Header metadata for a replay recording.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplayHeader {
    /// Replay format version.
    pub version: u32,
    /// The RNG seed used for this simulation.
    pub seed: u64,
    /// Tick rate used.
    pub tick_rate_hz: u32,
    /// Time scale used.
    pub time_scale: f64,
    /// Total number of frames recorded.
    pub frame_count: u64,
    /// ISO-8601 timestamp of when the recording started. Empty if it was not set with
    /// [`ReplayRecorder::set_recorded_at`].
    pub recorded_at: String,
}

// ---------------------------------------------------------------------------
// Recording
// ---------------------------------------------------------------------------

/// A complete replay recording — header, initial snapshot, and all frames.
///
/// Deserializing fails if the recording is not [valid](Self::validate).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "RecordingData")]
#[non_exhaustive]
pub struct Recording {
    /// Replay metadata.
    pub header: ReplayHeader,
    /// World state before the first recorded frame.
    pub initial_snapshot: WorldSnapshot,
    /// All recorded frames, by ascending tick.
    pub frames: Vec<FrameRecord>,
}

/// A recording before it was checked.
#[derive(Deserialize)]
#[serde(rename = "Recording")]
struct RecordingData {
    header: ReplayHeader,
    initial_snapshot: WorldSnapshot,
    frames: Vec<FrameRecord>,
}

impl TryFrom<RecordingData> for Recording {
    type Error = JoshuaError;

    fn try_from(data: RecordingData) -> Result<Self> {
        let recording = Self {
            header: data.header,
            initial_snapshot: data.initial_snapshot,
            frames: data.frames,
        };
        recording.validate()?;
        Ok(recording)
    }
}

impl Recording {
    /// Check that the recording can be played.
    ///
    /// The format version has to be [`REPLAY_VERSION`], the header has to match the number
    /// of frames, and the ticks of the frames have to ascend from the initial snapshot.
    pub fn validate(&self) -> Result<()> {
        let error = |message: String| Err(JoshuaError::ReplayError(message));
        if self.header.version != REPLAY_VERSION {
            return error(format!(
                "unsupported replay version {} (expected {REPLAY_VERSION})",
                self.header.version
            ));
        }
        if self.header.frame_count != self.frame_count() {
            return error(format!(
                "the header says {} frames, but there are {}",
                self.header.frame_count,
                self.frame_count()
            ));
        }
        let mut previous = self.initial_snapshot.tick;
        for frame in &self.frames {
            if frame.tick <= previous {
                return error(format!(
                    "frame of tick {} comes after tick {previous}",
                    frame.tick
                ));
            }
            previous = frame.tick;
        }
        Ok(())
    }

    /// The last recorded tick, or that of the initial snapshot if there are no frames.
    #[must_use]
    pub fn last_tick(&self) -> u64 {
        self.frames
            .last()
            .map_or(self.initial_snapshot.tick, |frame| frame.tick)
    }

    /// The first frame after a tick.
    fn frame_after(&self, tick: u64) -> Option<&FrameRecord> {
        // Usually the frames have no gaps, and the first guess is right.
        let guess = tick.saturating_sub(self.initial_snapshot.tick);
        if let Ok(index) = usize::try_from(guess)
            && let Some(frame) = self.frames.get(index)
            && Some(frame.tick) == tick.checked_add(1)
        {
            return Some(frame);
        }
        let index = self.frames.partition_point(|frame| frame.tick <= tick);
        self.frames.get(index)
    }

    /// Verify that the recording's seed matches the expected seed.
    #[must_use]
    pub fn verify_seed(&self, expected: u64) -> bool {
        self.header.seed == expected
    }

    /// Get a frame by tick number. Returns `None` if no frame was recorded for the tick.
    #[must_use]
    pub fn frame_at(&self, tick: u64) -> Option<&FrameRecord> {
        self.frame_after(tick.checked_sub(1)?)
            .filter(|frame| frame.tick == tick)
    }

    /// Total number of recorded frames.
    #[must_use]
    pub fn frame_count(&self) -> u64 {
        self.frames.len() as u64
    }
}

// ---------------------------------------------------------------------------
// ReplayRecorder
// ---------------------------------------------------------------------------

/// Records simulation frames for later playback.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplayRecorder {
    seed: u64,
    tick_rate_hz: u32,
    time_scale: f64,
    initial_snapshot: Option<WorldSnapshot>,
    frames: Vec<FrameRecord>,
    recorded_at: String,
}

impl ReplayRecorder {
    /// Create a new recorder for a simulation with the given parameters.
    #[must_use]
    pub fn new(seed: u64, tick_rate_hz: u32, time_scale: f64) -> Self {
        Self {
            seed,
            tick_rate_hz,
            time_scale,
            initial_snapshot: None,
            frames: Vec::new(),
            recorded_at: String::new(),
        }
    }

    /// Set the initial world snapshot (call before recording any frames).
    ///
    /// Its tick has to be lower than that of the first frame. A recording can start in the
    /// middle of a run.
    pub fn set_initial_snapshot(&mut self, snapshot: WorldSnapshot) {
        self.initial_snapshot = Some(snapshot);
    }

    /// Set the recording timestamp.
    pub fn set_recorded_at(&mut self, timestamp: impl Into<String>) {
        self.recorded_at = timestamp.into();
    }

    /// Record a single frame.
    pub fn record_frame(&mut self, frame: FrameRecord) {
        self.frames.push(frame);
    }

    /// Record a frame from tick data.
    pub fn record(
        &mut self,
        tick: u64,
        sim_time: f64,
        inputs: Vec<InputEntry>,
        events: Vec<TickEvent>,
    ) {
        self.frames.push(FrameRecord {
            tick,
            sim_time,
            inputs,
            events,
        });
    }

    /// Number of frames recorded so far.
    #[must_use]
    pub fn frame_count(&self) -> u64 {
        self.frames.len() as u64
    }

    /// Finalize the recording and produce a `Recording`.
    ///
    /// Returns an error if there is no initial snapshot, or if the ticks of the frames do
    /// not ascend from it.
    pub fn finish(self) -> Result<Recording> {
        let initial_snapshot = self.initial_snapshot.ok_or_else(|| {
            JoshuaError::ReplayError("no initial snapshot set on recorder".into())
        })?;
        debug!(
            seed = self.seed,
            frames = self.frames.len(),
            "replay recording finalized"
        );

        let recording = Recording {
            header: ReplayHeader {
                version: REPLAY_VERSION,
                seed: self.seed,
                tick_rate_hz: self.tick_rate_hz,
                time_scale: self.time_scale,
                frame_count: self.frames.len() as u64,
                recorded_at: self.recorded_at,
            },
            initial_snapshot,
            frames: self.frames,
        };
        recording.validate()?;
        Ok(recording)
    }
}

// ---------------------------------------------------------------------------
// ReplayPlayer
// ---------------------------------------------------------------------------

/// Plays back a recorded simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReplayPlayer {
    recording: Recording,
    current_tick: u64,
}

impl ReplayPlayer {
    /// Create a new player for the given recording.
    #[must_use]
    pub fn new(recording: Recording) -> Self {
        Self {
            current_tick: recording.initial_snapshot.tick,
            recording,
        }
    }

    /// The recording being played.
    #[must_use]
    pub fn recording(&self) -> &Recording {
        &self.recording
    }

    /// The tick of the frame played last, or of the initial snapshot at the beginning.
    #[must_use]
    pub fn current_tick(&self) -> u64 {
        self.current_tick
    }

    /// Whether playback has reached the end.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.current_tick >= self.recording.last_tick()
    }

    /// Total number of frames in the recording.
    #[must_use]
    pub fn total_frames(&self) -> u64 {
        self.recording.frame_count()
    }

    /// Get the initial world snapshot.
    #[must_use]
    pub fn initial_snapshot(&self) -> &WorldSnapshot {
        &self.recording.initial_snapshot
    }

    /// Advance to the next frame. Returns `None` when finished.
    pub fn next_frame(&mut self) -> Option<&FrameRecord> {
        let frame = self.recording.frame_after(self.current_tick)?;
        self.current_tick = frame.tick;
        Some(frame)
    }

    /// Peek at the next frame without advancing.
    #[must_use]
    pub fn peek_frame(&self) -> Option<&FrameRecord> {
        self.recording.frame_after(self.current_tick)
    }

    /// Seek to a specific tick: the next frame is the first one after it. Returns an error
    /// if out of range.
    pub fn seek(&mut self, tick: u64) -> Result<()> {
        trace!(tick, "replay seek");
        let range = self.recording.initial_snapshot.tick..=self.recording.last_tick();
        if !range.contains(&tick) {
            return Err(JoshuaError::ReplayError(format!(
                "tick {tick} out of range ({} to {})",
                range.start(),
                range.end()
            )));
        }
        self.current_tick = tick;
        Ok(())
    }

    /// Reset playback to the beginning.
    pub fn rewind(&mut self) {
        self.current_tick = self.recording.initial_snapshot.tick;
    }

    /// Verify the recording's seed matches the expected seed.
    #[must_use]
    pub fn verify_seed(&self, expected: u64) -> bool {
        self.recording.verify_seed(expected)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Entity, EntityKind, World};

    fn make_recording(seed: u64, frames: u64) -> Recording {
        let mut world = World::new();
        world.spawn(Entity::new("npc", EntityKind::Npc));
        let snapshot = world.snapshot(0);

        let mut recorder = ReplayRecorder::new(seed, 60, 1.0);
        recorder.set_initial_snapshot(snapshot);
        recorder.set_recorded_at("2026-03-25T00:00:00Z");

        for i in 1..=frames {
            recorder.record(i, i as f64 / 60.0, Vec::new(), Vec::new());
        }

        recorder.finish().unwrap()
    }

    #[test]
    fn input_entry_serde_roundtrip() {
        let entry = InputEntry {
            tick: 1,
            kind: "move".into(),
            payload: serde_json::json!({"x": 1.0}),
        };
        let json = serde_json::to_string(&entry).unwrap();
        let back: InputEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick, 1);
        assert_eq!(back.kind, "move");
    }

    #[test]
    fn frame_record_serde_roundtrip() {
        let frame = FrameRecord {
            tick: 42,
            sim_time: 0.7,
            inputs: vec![],
            events: vec![],
        };
        let json = serde_json::to_string(&frame).unwrap();
        let back: FrameRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick, 42);
    }

    #[test]
    fn replay_header_serde_roundtrip() {
        let header = ReplayHeader {
            version: 1,
            seed: 42,
            tick_rate_hz: 60,
            time_scale: 1.0,
            frame_count: 100,
            recorded_at: "2026-03-25T00:00:00Z".into(),
        };
        let json = serde_json::to_string(&header).unwrap();
        let back: ReplayHeader = serde_json::from_str(&json).unwrap();
        assert_eq!(back.seed, 42);
        assert_eq!(back.frame_count, 100);
    }

    #[test]
    fn recorder_finish_without_snapshot_errors() {
        let recorder = ReplayRecorder::new(0, 60, 1.0);
        assert!(recorder.finish().is_err());
    }

    #[test]
    fn recorder_produces_recording() {
        let recording = make_recording(42, 10);
        assert_eq!(recording.header.seed, 42);
        assert_eq!(recording.header.frame_count, 10);
        assert_eq!(recording.frame_count(), 10);
        assert!(recording.verify_seed(42));
        assert!(!recording.verify_seed(99));
    }

    #[test]
    fn recording_frame_at() {
        let recording = make_recording(0, 5);
        assert!(recording.frame_at(0).is_none()); // tick 0 = initial, no frame
        assert_eq!(recording.frame_at(1).unwrap().tick, 1);
        assert_eq!(recording.frame_at(5).unwrap().tick, 5);
        assert!(recording.frame_at(6).is_none());
    }

    #[test]
    fn recording_serde_roundtrip() {
        let recording = make_recording(42, 3);
        let json = serde_json::to_string(&recording).unwrap();
        let back: Recording = serde_json::from_str(&json).unwrap();
        assert_eq!(back.header.seed, 42);
        assert_eq!(back.frame_count(), 3);
    }

    #[test]
    fn player_playback() {
        let recording = make_recording(42, 5);
        let mut player = ReplayPlayer::new(recording);

        assert_eq!(player.current_tick(), 0);
        assert!(!player.is_finished());
        assert_eq!(player.total_frames(), 5);
        assert!(player.verify_seed(42));

        for expected_tick in 1..=5 {
            let frame = player.next_frame().unwrap();
            assert_eq!(frame.tick, expected_tick);
        }
        assert!(player.is_finished());
        assert!(player.next_frame().is_none());
    }

    #[test]
    fn player_peek() {
        let recording = make_recording(0, 3);
        let mut player = ReplayPlayer::new(recording);

        let peeked = player.peek_frame().unwrap();
        assert_eq!(peeked.tick, 1);
        assert_eq!(player.current_tick(), 0); // didn't advance

        player.next_frame();
        let peeked = player.peek_frame().unwrap();
        assert_eq!(peeked.tick, 2);
    }

    #[test]
    fn player_seek() {
        let recording = make_recording(0, 10);
        let mut player = ReplayPlayer::new(recording);

        player.seek(5).unwrap();
        assert_eq!(player.current_tick(), 5);

        assert!(player.seek(11).is_err());
    }

    #[test]
    fn player_rewind() {
        let recording = make_recording(0, 5);
        let mut player = ReplayPlayer::new(recording);

        player.next_frame();
        player.next_frame();
        assert_eq!(player.current_tick(), 2);

        player.rewind();
        assert_eq!(player.current_tick(), 0);
    }

    #[test]
    fn player_serde_roundtrip() {
        let recording = make_recording(42, 3);
        let player = ReplayPlayer::new(recording);
        let json = serde_json::to_string(&player).unwrap();
        let back: ReplayPlayer = serde_json::from_str(&json).unwrap();
        assert_eq!(back.total_frames(), 3);
    }

    #[test]
    fn recorder_serde_roundtrip() {
        let mut recorder = ReplayRecorder::new(42, 60, 1.0);
        recorder.record(1, 1.0 / 60.0, Vec::new(), Vec::new());
        let json = serde_json::to_string(&recorder).unwrap();
        let back: ReplayRecorder = serde_json::from_str(&json).unwrap();
        assert_eq!(back.frame_count(), 1);
    }

    #[test]
    fn recording_with_gaps() {
        let mut recorder = ReplayRecorder::new(0, 60, 1.0);
        recorder.set_initial_snapshot(World::new().snapshot(5));
        for tick in [10, 20, 30] {
            recorder.record(tick, 0.0, Vec::new(), Vec::new());
        }
        let recording = recorder.finish().unwrap();
        assert_eq!(recording.last_tick(), 30);
        assert_eq!(recording.frame_at(20).unwrap().tick, 20);
        for missing in [0, 5, 15, 31, u64::MAX] {
            assert!(recording.frame_at(missing).is_none());
        }

        let mut player = ReplayPlayer::new(recording);
        assert_eq!(player.current_tick(), 5);
        assert!(player.seek(4).is_err());
        player.seek(15).unwrap();
        assert_eq!(player.peek_frame().unwrap().tick, 20);
        assert_eq!(player.next_frame().unwrap().tick, 20);
        assert_eq!(player.next_frame().unwrap().tick, 30);
        assert!(player.next_frame().is_none());
        player.rewind();
        assert_eq!(player.next_frame().unwrap().tick, 10);
    }

    #[test]
    fn empty_recording_is_finished() {
        let mut player = ReplayPlayer::new(make_recording(0, 0));
        assert!(player.is_finished());
        assert!(player.next_frame().is_none());
    }

    #[test]
    fn broken_recordings_are_not_loaded() {
        let json = serde_json::to_value(make_recording(0, 3)).unwrap();
        assert!(serde_json::from_value::<Recording>(json.clone()).is_ok());

        let mut version = json.clone();
        version["header"]["version"] = 2.into();
        assert!(serde_json::from_value::<Recording>(version).is_err());

        let mut truncated = json.clone();
        truncated["frames"].as_array_mut().unwrap().pop();
        assert!(serde_json::from_value::<Recording>(truncated).is_err());

        let mut repeated = json;
        repeated["frames"][2]["tick"] = 2.into();
        assert!(serde_json::from_value::<Recording>(repeated).is_err());
    }

    #[test]
    fn frame_from_a_tick_result() {
        let mut sim = crate::simulation::Simulation::with_defaults().unwrap();
        sim.spawn(Entity::new("e", EntityKind::Prop));
        sim.start().unwrap();
        let input = InputEntry::new(1, "jump", serde_json::Value::Null);
        let frame = FrameRecord::new(sim.step().unwrap(), vec![input]);
        assert_eq!((frame.tick, frame.events.len()), (1, 1));
        assert_eq!(frame.inputs[0].kind, "jump");
    }
}
