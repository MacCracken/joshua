//! Video — watch videos, and make some of simulations, via tarang.
//!
//! ```no_run
//! use std::fs::File;
//! use joshua::media::{VideoOptions, VideoReader, VideoRecorder, WatchOptions, watch};
//! use joshua::{Simulation, SimulationConfig};
//!
//! // Film a simulation from above.
//! let mut sim = Simulation::new(SimulationConfig::new().with_max_ticks(Some(600)))?;
//! let mut recorder = VideoRecorder::new(File::create("run.mp4")?, VideoOptions::default())?;
//! sim.start()?;
//! while sim.step().is_ok() {
//!     if sim.tick_count() % 2 == 0 {
//!         recorder.add_frame(sim.world())?;
//!     }
//! }
//! recorder.finish()?;
//!
//! // Watch it.
//! let summary = watch(VideoReader::new(File::open("run.mp4")?)?, &WatchOptions::default())?;
//! println!("{}", summary.describe());
//! # Ok::<(), joshua::JoshuaError>(())
//! ```

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::fmt::Write as _;
use std::io::{Read, Seek, Write};
use std::time::Duration;

use openh264::formats::YUVSource;
use serde::{Deserialize, Serialize};
use tarang::ai::{
    SceneDetectionConfig, SceneDetector, ThumbnailConfig, ThumbnailFormat, ThumbnailGenerator,
};
use tarang::core::{PixelFormat, TarangError, VideoCodec, VideoFrame};
use tarang::video::{DecoderConfig, OpenH264Encoder, OpenH264EncoderConfig, VideoDecoder};
use tracing::debug;

use crate::error::{JoshuaError, Result};
use crate::npc::MemoryEntry;
use crate::world::{Entity, EntityKind, World};

mod mp4;

use mp4::{Mp4Reader, Mp4Writer};

fn media_error(e: TarangError) -> JoshuaError {
    JoshuaError::MediaError(e.to_string())
}

// ---------------------------------------------------------------------------
// VideoReader
// ---------------------------------------------------------------------------

/// Decodes the video of an MP4 file, frame by frame.
///
/// H.264 always works. For others, enable the feature of tarang with the decoder in your own
/// `Cargo.toml`, such as `dav1d` for AV1. Those need a library on the system.
pub struct VideoReader<R> {
    file: Mp4Reader<R>,
    decoder: Decoder,
    /// Decoded frames that were not returned yet.
    decoded: VecDeque<VideoFrame>,
    /// When the frames in the decoder are shown. It returns them in that order, but does not
    /// know the times.
    times: BinaryHeap<Reverse<Duration>>,
    finished: bool,
}

enum Decoder {
    H264(openh264::decoder::Decoder),
    Other(VideoDecoder),
}

impl Decoder {
    fn new(codec: VideoCodec) -> Result<Self> {
        if codec == VideoCodec::H264 {
            use openh264::decoder::{Decoder, DecoderConfig, Flush};
            let config = DecoderConfig::new().flush_after_decode(Flush::NoFlush);
            let api = openh264::OpenH264API::from_source();
            let decoder = Decoder::with_api_config(api, config).map_err(h264_error)?;
            Ok(Self::H264(decoder))
        } else {
            let config = DecoderConfig::for_codec(codec).map_err(media_error)?;
            let decoder = VideoDecoder::new(config).map_err(media_error)?;
            Ok(Self::Other(decoder))
        }
    }

    /// Decode a compressed frame. That can complete any number of frames, also earlier ones.
    fn decode(&mut self, data: &[u8], time: Duration) -> Result<Vec<VideoFrame>> {
        match self {
            Self::H264(decoder) => {
                let frame = decoder.decode(data).map_err(h264_error)?;
                Ok(frame.as_ref().map(copy_frame).into_iter().collect())
            }
            Self::Other(decoder) => {
                decoder.send_packet(data, time).map_err(media_error)?;
                Ok(drain(decoder))
            }
        }
    }

    /// The frames that are still in the decoder after the last one was given to it.
    fn finish(&mut self) -> Result<Vec<VideoFrame>> {
        match self {
            Self::H264(decoder) => {
                let frames = decoder.flush_remaining().map_err(h264_error)?;
                Ok(frames.iter().map(copy_frame).collect())
            }
            Self::Other(decoder) => {
                decoder.flush().map_err(media_error)?;
                Ok(drain(decoder))
            }
        }
    }
}

fn drain(decoder: &mut VideoDecoder) -> Vec<VideoFrame> {
    let mut frames: Vec<_> = std::iter::from_fn(|| decoder.receive_frame().ok()).collect();
    frames.reverse(); // it hands out the latest first
    frames
}

fn h264_error(e: openh264::Error) -> JoshuaError {
    JoshuaError::MediaError(format!("H.264: {e}"))
}

/// Copy the picture out of the decoder, without the padding at the end of its rows.
fn copy_frame(source: &impl YUVSource) -> VideoFrame {
    let (width, height) = source.dimensions();
    let strides = source.strides();
    let half = (width.div_ceil(2), height.div_ceil(2));
    let planes = [
        (source.y(), strides.0, width, height),
        (source.u(), strides.1, half.0, half.1),
        (source.v(), strides.2, half.0, half.1),
    ];
    let mut data = Vec::with_capacity(width * height + 2 * half.0 * half.1);
    for (plane, stride, width, height) in planes {
        for row in plane.chunks(stride.max(1)).take(height) {
            data.extend_from_slice(&row[..width.min(row.len())]);
        }
    }
    VideoFrame::new(
        data.into(),
        PixelFormat::Yuv420p,
        width as u32,
        height as u32,
        Duration::ZERO,
    )
}

impl<R> std::fmt::Debug for VideoReader<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoReader").finish_non_exhaustive()
    }
}

impl<R: Read + Seek> VideoReader<R> {
    /// Open an MP4 file.
    ///
    /// Returns an error if it has no video, or none that can be decoded.
    pub fn new(reader: R) -> Result<Self> {
        let file = Mp4Reader::new(reader)?;
        Ok(Self {
            decoder: Decoder::new(file.codec)?,
            file,
            decoded: VecDeque::new(),
            times: BinaryHeap::new(),
            finished: false,
        })
    }

    /// Width and height of the video in pixels.
    #[must_use]
    pub fn size(&self) -> (u32, u32) {
        (self.file.width, self.file.height)
    }

    /// Number of frames in the file.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.file.sample_count
    }

    /// Length of the video in seconds.
    #[must_use]
    pub fn duration_secs(&self) -> f64 {
        self.file.duration_secs
    }

    /// Decode the next frame. `None` at the end.
    pub fn next_frame(&mut self) -> Result<Option<VideoFrame>> {
        while self.decoded.is_empty() && !self.finished {
            if let Some((data, seconds)) = self.file.next_sample()? {
                let time = Duration::try_from_secs_f64(seconds).unwrap_or_default();
                self.times.push(Reverse(time));
                self.decoded.extend(self.decoder.decode(&data, time)?);
            } else {
                self.finished = true;
                self.decoded.extend(self.decoder.finish()?);
            }
        }
        let Some(mut frame) = self.decoded.pop_front() else {
            return Ok(None);
        };
        if let Some(Reverse(time)) = self.times.pop() {
            frame.timestamp = time;
        }
        Ok(Some(frame))
    }
}

// ---------------------------------------------------------------------------
// Watching
// ---------------------------------------------------------------------------

/// Options for [`watch`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WatchOptions {
    /// Width of the pictures of the scenes in pixels. 0 for no pictures.
    pub picture_width: u32,
    /// Cuts that follow the one before sooner than this many seconds are ignored.
    pub min_scene_secs: f64,
}

impl Default for WatchOptions {
    fn default() -> Self {
        Self {
            picture_width: 320,
            min_scene_secs: 1.0,
        }
    }
}

/// A part of a video without a cut.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Scene {
    /// When it starts, in seconds.
    pub start_secs: f64,
    /// When it ends, in seconds.
    pub end_secs: f64,
    /// The most detailed frame of the scene as a JPEG file. Empty if none was asked for.
    pub picture: Vec<u8>,
}

/// What there is to see in a video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VideoSummary {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Number of frames.
    pub frames: u64,
    /// The scenes, in order.
    pub scenes: Vec<Scene>,
}

impl VideoSummary {
    /// Length of the video in seconds.
    #[must_use]
    pub fn duration_secs(&self) -> f64 {
        self.scenes.last().map_or(0.0, |scene| scene.end_secs)
    }

    /// Describe the video in a sentence.
    #[must_use]
    pub fn describe(&self) -> String {
        let mut text = format!(
            "A video of {:.1} seconds with {} scene{}",
            self.duration_secs(),
            self.scenes.len(),
            if self.scenes.len() == 1 { "" } else { "s" },
        );
        for (i, scene) in self.scenes.iter().skip(1).enumerate() {
            let before = if i == 0 { ": it cuts at" } else { "," };
            let _ = write!(text, "{before} {:.1} s", scene.start_secs);
        }
        text
    }

    /// A memory of having watched the video, for [`NpcMemory::push`](crate::NpcMemory::push).
    #[must_use]
    pub fn to_memory(&self, tick: u64) -> MemoryEntry {
        MemoryEntry::Perceived {
            tick,
            description: self.describe(),
        }
    }
}

/// Watch a video to the end: find its scenes, and take a picture of each.
pub fn watch<R: Read + Seek>(
    mut video: VideoReader<R>,
    options: &WatchOptions,
) -> Result<VideoSummary> {
    let min_scene_duration = Duration::try_from_secs_f64(options.min_scene_secs)
        .map_err(|e| JoshuaError::InvalidParameter(format!("min_scene_secs: {e}")))?;
    let mut detector = SceneDetector::new(SceneDetectionConfig {
        min_scene_duration,
        ..SceneDetectionConfig::default()
    });
    let photographer = || {
        ThumbnailGenerator::new(ThumbnailConfig {
            width: options.picture_width,
            height: 0, // as it follows from the width
            format: ThumbnailFormat::Jpeg,
            max_thumbnails: 1,
            min_variance: 0.0,
            ..ThumbnailConfig::default()
        })
    };
    let finish_scene = |start: f64, end: f64, pictures: &ThumbnailGenerator| -> Result<Scene> {
        let picture = if options.picture_width > 0 {
            let pictures = pictures.generate().map_err(media_error)?;
            pictures.into_iter().next().map(|p| p.data)
        } else {
            None
        };
        Ok(Scene {
            start_secs: start,
            end_secs: end,
            picture: picture.unwrap_or_default(),
        })
    };

    let (width, height) = video.size();
    let mut scenes = Vec::new();
    let mut start = 0.0;
    let mut pictures = photographer();
    let mut frames = 0;
    while let Some(frame) = video.next_frame()? {
        frames += 1;
        if detector.feed_frame(&frame).is_some() {
            let now = frame.timestamp.as_secs_f64();
            scenes.push(finish_scene(start, now, &pictures)?);
            start = now;
            pictures = photographer();
        }
        if options.picture_width > 0 {
            pictures.consider_frame(&frame, false);
        }
    }
    if frames == 0 {
        return Err(JoshuaError::MediaError("no frame could be decoded".into()));
    }
    let end = video.duration_secs().max(start);
    scenes.push(finish_scene(start, end, &pictures)?);
    debug!(frames, scenes = scenes.len(), "video watched");
    Ok(VideoSummary {
        width,
        height,
        frames,
        scenes,
    })
}

// ---------------------------------------------------------------------------
// VideoRecorder
// ---------------------------------------------------------------------------

/// Options for a [`VideoRecorder`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct VideoOptions {
    /// Width in pixels. Even.
    pub width: u32,
    /// Height in pixels. Even.
    pub height: u32,
    /// Frames per second.
    pub fps: u32,
    /// Bits per second to aim at.
    pub bitrate: u32,
    /// The point in the middle of the picture: X and Z in world space.
    pub center: [f64; 2],
    /// How much of the world is in the picture from left to right, in units.
    pub view_width: f64,
}

impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            fps: 30,
            bitrate: 4_000_000,
            center: [0.0; 2],
            view_width: 100.0,
        }
    }
}

/// Films a world from above, as an MP4 file with H.264.
///
/// X goes to the right and Z goes down. Each active entity is a dot in the color of its
/// kind: NPCs are orange, players blue, projectiles red, triggers violet, props gray and
/// others green. NPCs and players have a line in the direction they face, which is -Z without
/// a yaw. The grid lines are 10 units apart.
pub struct VideoRecorder<W> {
    options: VideoOptions,
    encoder: OpenH264Encoder,
    file: Mp4Writer<W>,
    frames: u64,
}

impl<W> std::fmt::Debug for VideoRecorder<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoRecorder")
            .field("options", &self.options)
            .field("frames", &self.frames)
            .finish_non_exhaustive()
    }
}

impl<W: Write + Seek> VideoRecorder<W> {
    /// Start a video.
    ///
    /// Returns an error if the width or height is odd, 0 or more than 4096, or another option
    /// is not usable.
    pub fn new(writer: W, options: VideoOptions) -> Result<Self> {
        let VideoOptions {
            width,
            height,
            fps,
            bitrate,
            center,
            view_width,
        } = options;
        let usable = width <= 4096
            && height <= 4096
            && (1..=240).contains(&fps)
            && bitrate > 0
            && center.iter().all(|v| v.is_finite())
            && view_width.is_finite()
            && view_width > 0.0;
        if !usable {
            return Err(JoshuaError::InvalidParameter(format!(
                "unusable video options: {options:?}"
            )));
        }
        let encoder = OpenH264Encoder::new(&OpenH264EncoderConfig {
            width,
            height,
            bitrate_bps: bitrate,
            frame_rate_num: fps,
            frame_rate_den: 1,
        })
        .map_err(media_error)?;
        Ok(Self {
            encoder,
            file: Mp4Writer::new(writer, width, height, fps)?,
            options,
            frames: 0,
        })
    }

    /// Add a frame that shows the world as it is now.
    pub fn add_frame(&mut self, world: &World) -> Result<()> {
        let picture = Picture::of(world, &self.options);
        let (width, height) = (self.options.width, self.options.height);
        let time = Duration::from_secs(self.frames) / self.options.fps;
        let frame = VideoFrame::new(
            picture.pixels.into(),
            PixelFormat::Rgb24,
            width,
            height,
            time,
        )
        .convert_to(PixelFormat::Yuv420p)
        .map_err(media_error)?;
        let data = self.encoder.encode(&frame).map_err(media_error)?;
        self.file.write_frame(&data)?;
        self.frames += 1;
        Ok(())
    }

    /// Complete the file. Without this, it cannot be played.
    ///
    /// Returns an error if there are no frames.
    pub fn finish(self) -> Result<W> {
        self.file.finish()
    }
}

/// An RGB picture.
struct Picture {
    width: i64,
    height: i64,
    pixels: Vec<u8>,
}

impl Picture {
    fn of(world: &World, options: &VideoOptions) -> Self {
        const BACKGROUND: [u8; 3] = [22, 24, 30];
        const GRID: [u8; 3] = [44, 48, 58];

        let mut picture = Self {
            width: options.width.into(),
            height: options.height.into(),
            pixels: BACKGROUND.repeat(options.width as usize * options.height as usize),
        };
        let scale = f64::from(options.width) / options.view_width; // pixels per unit
        let middle = [options.width, options.height].map(|v| f64::from(v) / 2.0);
        let to_pixel = |x: f64, z: f64| {
            [
                middle[0] + (x - options.center[0]) * scale,
                middle[1] + (z - options.center[1]) * scale,
            ]
        };

        // Lines that are closer together than this would fill the picture.
        if 10.0 * scale >= 8.0 {
            for axis in 0..2 {
                let half = middle[axis] / scale;
                let first = ((options.center[axis] - half) / 10.0).ceil() as i64;
                let last = ((options.center[axis] + half) / 10.0).floor() as i64;
                for line in first..=last {
                    let at = line as f64 * 10.0;
                    let at = to_pixel(at, at)[axis] as i64;
                    if axis == 0 {
                        picture.fill(at, 0, 1, picture.height, GRID);
                    } else {
                        picture.fill(0, at, picture.width, 1, GRID);
                    }
                }
            }
        }

        let radius = (f64::from(options.width) / 160.0).max(2.0);
        for entity in world.entities().filter(|e| e.active) {
            let [x, y] = to_pixel(entity.position[0], entity.position[2]);
            let near = |v: f64, size: i64| v > -2.0 * radius && v < size as f64 + 2.0 * radius;
            if !(near(x, picture.width) && near(y, picture.height)) {
                continue;
            }
            let color = color_of(entity);
            let small = matches!(entity.kind, EntityKind::Projectile);
            picture.dot(x, y, if small { radius / 2.0 } else { radius }, color);
            if matches!(entity.kind, EntityKind::Npc | EntityKind::Player) {
                let (sin, cos) = entity.rotation[1].sin_cos();
                for step in 0..=8 {
                    let distance = radius * (1.0 + f64::from(step) / 8.0);
                    let thickness = (radius / 4.0).max(1.0);
                    picture.dot(x - sin * distance, y - cos * distance, thickness, color);
                }
            }
        }
        picture
    }

    fn fill(&mut self, left: i64, top: i64, width: i64, height: i64, color: [u8; 3]) {
        for y in top.max(0)..(top + height).min(self.height) {
            for x in left.max(0)..(left + width).min(self.width) {
                self.set(x, y, color);
            }
        }
    }

    fn dot(&mut self, x: f64, y: f64, radius: f64, color: [u8; 3]) {
        for row in (y - radius).floor() as i64..=(y + radius).ceil() as i64 {
            for column in (x - radius).floor() as i64..=(x + radius).ceil() as i64 {
                let (dx, dy) = (column as f64 + 0.5 - x, row as f64 + 0.5 - y);
                if dx * dx + dy * dy <= radius * radius {
                    self.set(column, row, color);
                }
            }
        }
    }

    fn set(&mut self, x: i64, y: i64, color: [u8; 3]) {
        if (0..self.width).contains(&x) && (0..self.height).contains(&y) {
            let at = ((y * self.width + x) * 3) as usize;
            self.pixels[at..at + 3].copy_from_slice(&color);
        }
    }
}

fn color_of(entity: &Entity) -> [u8; 3] {
    match entity.kind {
        EntityKind::Npc => [255, 159, 64],
        EntityKind::Player => [77, 163, 255],
        EntityKind::Projectile => [255, 84, 84],
        EntityKind::Trigger => [170, 120, 255],
        EntityKind::Prop => [150, 156, 168],
        EntityKind::Custom(_) => [92, 201, 128],
    }
}

#[cfg(test)]
mod tests;
