use std::io::Cursor;

use super::*;

/// Made with ffmpeg: a sound track, then an H.264 video in High profile with B-frames. It
/// shows a test pattern for 1.5 s and white for another 1.5 s, at 20 frames per second.
const TWO_SCENES: &[u8] = include_bytes!("../../tests/data/two_scenes.mp4");

fn brightness(frame: &VideoFrame) -> f64 {
    let luma = &frame.data[..(frame.width * frame.height) as usize];
    luma.iter().map(|v| f64::from(*v)).sum::<f64>() / luma.len() as f64
}

#[test]
fn video_of_another_program_is_decoded() {
    let mut video = VideoReader::new(Cursor::new(TWO_SCENES)).unwrap();
    assert_eq!(video.size(), (96, 64));
    assert_eq!(video.frame_count(), 60);
    assert!((video.duration_secs() - 3.0).abs() < 0.01);

    let mut times = Vec::new();
    let mut levels = Vec::new();
    while let Some(frame) = video.next_frame().unwrap() {
        times.push(frame.timestamp.as_secs_f64());
        levels.push(brightness(&frame));
    }
    assert_eq!(times.len(), 60);
    for (i, time) in times.iter().enumerate() {
        assert!(
            (time - i as f64 / 20.0).abs() < 1e-6,
            "frame {i} is at {time}"
        );
    }
    // White from frame 30 on, and only then: the frames are in the right order.
    let white: Vec<bool> = levels.iter().map(|level| *level > 220.0).collect();
    assert_eq!(white.iter().position(|w| *w), Some(30));
    assert!(white[30..].iter().all(|w| *w));
}

#[test]
fn watching_finds_the_scenes() {
    let video = VideoReader::new(Cursor::new(TWO_SCENES)).unwrap();
    let summary = watch(video, &WatchOptions::default()).unwrap();
    assert_eq!((summary.frames, summary.scenes.len()), (60, 2));
    assert!((summary.scenes[1].start_secs - 1.5).abs() < 0.01);
    assert_eq!(summary.scenes[0].end_secs, summary.scenes[1].start_secs);
    assert_eq!(
        summary.describe(),
        "A video of 3.0 seconds with 2 scenes: it cuts at 1.5 s"
    );
    for scene in &summary.scenes {
        assert!(scene.picture.starts_with(&[0xFF, 0xD8]), "not a JPEG file");
    }
    let memory = summary.to_memory(7);
    assert_eq!(memory.tick(), 7);

    let json = serde_json::to_string(&summary).unwrap();
    assert_eq!(
        serde_json::from_str::<VideoSummary>(&json).unwrap(),
        summary
    );
}

#[test]
fn pictures_are_optional() {
    let video = VideoReader::new(Cursor::new(TWO_SCENES)).unwrap();
    let options = WatchOptions {
        picture_width: 0,
        min_scene_secs: 10.0,
    };
    let summary = watch(video, &options).unwrap();
    assert!(summary.scenes.iter().all(|s| s.picture.is_empty()));

    let video = VideoReader::new(Cursor::new(TWO_SCENES)).unwrap();
    let options = WatchOptions {
        min_scene_secs: -1.0,
        ..options
    };
    assert!(watch(video, &options).is_err());
}

fn options() -> VideoOptions {
    VideoOptions {
        width: 320,
        height: 240,
        fps: 10,
        bitrate: 1_000_000,
        center: [0.0; 2],
        view_width: 32.0,
    }
}

/// An RGB pixel of a frame.
fn pixel(frame: &VideoFrame, x: usize, y: usize) -> [i32; 3] {
    let rgb = frame.convert_to(PixelFormat::Rgb24).unwrap();
    let at = (y * frame.width as usize + x) * 3;
    std::array::from_fn(|i| i32::from(rgb.data[at + i]))
}

#[test]
fn recorded_simulation_can_be_watched() {
    let mut world = World::new();
    let mut npc = Entity::new("npc", EntityKind::Npc);
    npc.position = [-10.0, 5.0, 0.0];
    let id = world.spawn(npc);
    let mut hidden = Entity::new("hidden", EntityKind::Player);
    hidden.active = false;
    world.spawn(hidden);

    let mut recorder = VideoRecorder::new(Cursor::new(Vec::new()), options()).unwrap();
    for frame in 0..20 {
        world.get_mut(id).unwrap().position[0] = -10.0 + f64::from(frame);
        recorder.add_frame(&world).unwrap();
    }
    let file = recorder.finish().unwrap().into_inner();

    let mut video = VideoReader::new(Cursor::new(&file)).unwrap();
    assert_eq!(video.size(), (320, 240));
    assert!((video.duration_secs() - 2.0).abs() < 1e-9);
    let mut frames = Vec::new();
    while let Some(frame) = video.next_frame().unwrap() {
        frames.push(frame);
    }
    assert_eq!(frames.len(), 20);
    // It moves 10 pixels per frame, from x = 60 to 250. Orange has much red and little blue.
    for (i, frame) in frames.iter().enumerate() {
        let [r, _, b] = pixel(frame, 60 + 10 * i, 120);
        assert!(r > 180 && b < 140, "frame {i}: {r} {b}");
    }
    let [r, g, b] = pixel(&frames[19], 60, 125);
    assert!(r < 70 && g < 70 && b < 80, "it was there {r} {g} {b}");

    let summary = watch(
        VideoReader::new(Cursor::new(&file)).unwrap(),
        &WatchOptions::default(),
    )
    .unwrap();
    assert_eq!(summary.scenes.len(), 1);
}

#[test]
fn entities_outside_of_the_picture_are_left_out() {
    let mut world = World::new();
    for position in [[1e300, 0.0, 0.0], [f64::NAN; 3], [0.0, 0.0, -1e9]] {
        let mut entity = Entity::new("far", EntityKind::Player);
        entity.position = position;
        world.spawn(entity);
    }
    let empty = Picture::of(&World::new(), &options());
    assert!(Picture::of(&world, &options()).pixels == empty.pixels);
}

#[test]
fn unusable_options_are_refused() {
    let change: [fn(&mut VideoOptions); 7] = [
        |o| o.width = 0,
        |o| o.width = 321,
        |o| o.height = 5000,
        |o| o.fps = 0,
        |o| o.bitrate = 0,
        |o| o.view_width = 0.0,
        |o| o.center[1] = f64::NAN,
    ];
    for change in change {
        let mut options = options();
        change(&mut options);
        let file = Cursor::new(Vec::new());
        assert!(
            VideoRecorder::new(file, options.clone()).is_err(),
            "{options:?}"
        );
    }
    let recorder = VideoRecorder::new(Cursor::new(Vec::new()), options()).unwrap();
    assert!(recorder.finish().is_err());
}

/// Not a test: writes a video to look at.
#[test]
#[ignore = "writes a file, for checking it with another player"]
fn write_sample() {
    let path = std::env::var("JOSHUA_SAMPLE_VIDEO").unwrap();
    let file = std::fs::File::create(path).unwrap();
    let options = VideoOptions {
        view_width: 60.0,
        ..VideoOptions::default()
    };
    let mut recorder = VideoRecorder::new(file, options).unwrap();
    for frame in 0..90 {
        let time = f64::from(frame) / 30.0;
        let mut world = World::new();
        let kinds = [
            EntityKind::Npc,
            EntityKind::Player,
            EntityKind::Projectile,
            EntityKind::Trigger,
            EntityKind::Prop,
            EntityKind::Custom("tree".into()),
        ];
        for (i, kind) in kinds.into_iter().enumerate() {
            let angle = time + i as f64;
            let mut entity = Entity::new("e", kind);
            entity.position = [angle.cos() * 12.0, 0.0, angle.sin() * 12.0];
            entity.rotation[1] = -angle;
            world.spawn(entity);
        }
        recorder.add_frame(&world).unwrap();
    }
    recorder.finish().unwrap();
}
