//! A longer clip set to repeat plays every pass, not every other one.
//!
//! The report: a file source with `at_end = "repeat"` went round, then
//! Programme and Preview stood on one frame for exactly one clip length, then
//! the next pass played, then it froze again, and the source was judged
//! stalled in the frozen pass. A two second clip went round too fast to show
//! it. These go round at least four times and watch the frames that reach the
//! programme's compositor, by the wall clock, through every pass.

use super::*;
use std::sync::atomic::AtomicU64;

/// A clip `secs` long with picture and sound, 25 frames a second. AVI with
/// JPEG pictures, which every GStreamer install can write.
fn write_clip(name: &str, secs: u32) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("gmx-clip-repeat-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("clip.avi");
    let desc = format!(
        "videotestsrc num-buffers={} pattern=ball ! video/x-raw,width=320,height=180,framerate=25/1 ! jpegenc ! \
         avimux name=m ! filesink location=\"{}\" \
         audiotestsrc num-buffers={} samplesperbuffer=1024 ! audio/x-raw,format=S16LE,rate=44100,channels=2 ! m.",
        secs * 25,
        path.display().to_string().replace('\\', "/"),
        secs * 44100 / 1024 + 1,
    );
    let pipeline = gst::parse::launch(&desc).ok()?;
    pipeline.set_state(gst::State::Playing).ok()?;
    let done = pipeline.bus()?.timed_pop_filtered(
        gst::ClockTime::from_seconds(60),
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    let _ = pipeline.set_state(gst::State::Null);
    done.filter(|m| m.type_() == gst::MessageType::Eos).map(|_| path)
}

/// A 640x360 H.264 MP4 with AAC sound, `secs` long, the kind of file of the
/// report: High profile with B-frames, as ffmpeg and most cameras write it.
/// `None` where this GStreamer cannot write one.
fn write_mp4(name: &str, secs: u32) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("gmx-clip-repeat-mp4-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("clip.mp4");
    let desc = format!(
        "videotestsrc num-buffers={} pattern=ball ! video/x-raw,width=640,height=360,framerate=30/1 ! \
         x264enc speed-preset=veryfast key-int-max=60 bframes=2 ! video/x-h264,profile=high ! h264parse ! mp4mux name=m ! filesink location=\"{}\" \
         audiotestsrc num-buffers={} samplesperbuffer=1024 ! audio/x-raw,rate=48000,channels=2 ! audioconvert ! \
         avenc_aac ! aacparse ! m.",
        secs * 30,
        path.display().to_string().replace('\\', "/"),
        secs * 48000 / 1024 + 1,
    );
    let pipeline = gst::parse::launch(&desc).ok()?;
    pipeline.set_state(gst::State::Playing).ok()?;
    let done = pipeline.bus()?.timed_pop_filtered(
        gst::ClockTime::from_seconds(60),
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    let _ = pipeline.set_state(gst::State::Null);
    done.filter(|m| m.type_() == gst::MessageType::Eos).map(|_| path)
}

/// Pictures reaching a pad, and the longest wall clock stretch on one.
///
/// A frame is counted when its picture differs from the one before. Counting
/// buffers is not enough: the source's `videorate` keeps a pad fed with
/// copies of its last frame when the decoder gives no more, so a pass that
/// stood on one picture still sent a full pass of buffers. The ball in the
/// test pattern moves every frame, so every real frame is a new picture.
#[derive(Default)]
struct Arrivals {
    frames: AtomicU64,
    longest_ms: AtomicU64,
    last: parking_lot::Mutex<Option<(Instant, u64)>>,
}

/// A cheap fingerprint of a picture: every 61st byte of it, close enough
/// together that the ball moving by a frame always changes some.
fn fingerprint(buffer: &gst::BufferRef) -> Option<u64> {
    let map = buffer.map_readable().ok()?;
    Some(map.iter().step_by(61).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)))
}

impl Arrivals {
    fn watch(self: &Arc<Self>, pad: &gst::Pad) {
        let me = self.clone();
        pad.add_probe(gst::PadProbeType::BUFFER, move |_, info| {
            let Some(print) = info.buffer().and_then(|b| fingerprint(b)) else { return gst::PadProbeReturn::Ok };
            let now = Instant::now();
            let mut last = me.last.lock();
            match *last {
                Some((_, before)) if before == print => {}
                Some((at, _)) => {
                    me.frames.fetch_add(1, Ordering::Relaxed);
                    me.longest_ms.fetch_max((now - at).as_millis() as u64, Ordering::Relaxed);
                    *last = Some((now, print));
                }
                None => {
                    me.frames.fetch_add(1, Ordering::Relaxed);
                    *last = Some((now, print));
                }
            }
            gst::PadProbeReturn::Ok
        });
    }
    /// Counted from now on: the longest stretch on one picture.
    fn reset(&self) {
        if let Some((at, _)) = self.last.lock().as_mut() {
            *at = Instant::now();
        }
        self.longest_ms.store(0, Ordering::Relaxed);
    }
}

/// What a run of a repeating clip saw.
struct Passes {
    /// New pictures into the programme's compositor between one end and the
    /// next.
    per_pass: Vec<u64>,
    /// Wall clock milliseconds between one end and the next.
    lengths_ms: Vec<u64>,
    ended: usize,
    left_live: Vec<SourceState>,
    restarted: bool,
    /// The video decoders the clip was opened with.
    decoders: Vec<String>,
}

/// How the clip is played: in what file, and with the mosaic up or not.
#[derive(Clone, Copy)]
struct Setup {
    mp4: bool,
    mosaic: bool,
}

/// Programme frames, and the mosaic tile's when it is up.
struct Seen {
    programme: Arc<Arrivals>,
    tile: Arc<Arrivals>,
}

async fn go_round(name: &str, secs: u32, passes: usize, setup: Setup) -> Option<(Passes, Seen)> {
    let _ = gst::init();
    let written = if setup.mp4 { write_mp4(name, secs) } else { write_clip(name, secs) };
    // The decoders a running core opens a file with: the catalogue's, ahead of
    // gst-libav's (`probe::apply_decoder_ranks` does this at start). For H.264
    // that is openh264 where it is installed.
    crate::catalogue::libav::prefer_over_libav(&crate::catalogue::global());
    // And the decoder the probe chose, raised above the rest as
    // `probe::apply_decoder_ranks` raises it: on a machine without hardware
    // decode that is openh264, the decoder of the report.
    if setup.mp4 {
        if let Some(f) = gst::ElementFactory::find("openh264dec") {
            f.set_rank(gst::Rank::PRIMARY + 256);
        }
    }
    let Some(path) = written else {
        println!("skipping: could not write the test clip");
        return None;
    };
    let mut cfg = programme_config(crate::config::Accel::Software);
    if setup.mosaic {
        cfg.multiview.enabled = true;
        cfg.multiview.width = 320;
        cfg.multiview.height = 180;
        cfg.multiview.fps = 15;
        cfg.multiview.linger_secs = 0;
    }
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    if setup.mosaic {
        let shape = crate::multiview::MultiviewShape { fps: 15, width: 320, height: 180 };
        mix.multiview_demand_inline(DemandAt { demand: Demand::Build(shape), generation: mix.mv.generation() })
            .expect("a subscriber builds the mosaic");
    }
    let uri = crate::input::file_uri(&path);
    let src: SourceConfig =
        toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\nparams = {{ at_end = \"repeat\" }}\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let arrivals = Arc::new(Arrivals::default());
    let mut watched = 0;
    mix.sources.iter().find(|s| s.input.id == id).unwrap().branch.pads.each(|pad| {
        arrivals.watch(pad);
        watched += 1;
    });
    assert!(watched > 0, "the clip is drawn on no compositor pad");

    let tile = Arc::new(Arrivals::default());
    let mut events = mix.events.subscribe();
    let mut run = Passes { per_pass: vec![], lengths_ms: vec![], ended: 0, left_live: vec![], restarted: false, decoders: vec![] };
    let mut live = false;
    let mut mark: Option<(Instant, u64)> = None;
    // A healthy run takes `passes` lengths after the first end. A frozen pass
    // takes two, so the time is the healthy run's with a margin under that.
    let until = Instant::now() + Duration::from_secs(secs as u64 * (passes as u64 + 1) + 4);
    let mut next_tick = Instant::now();
    while Instant::now() < until && run.ended <= passes {
        while let Ok(ev) = bus.try_recv() {
            let _ = mix.handle(Command::Bus(ev));
        }
        while let Ok(cmd) = cmds.try_recv() {
            run.restarted |= matches!(cmd, Command::RetrySource(..) | Command::RestartSource(_));
            let _ = mix.handle(cmd);
        }
        if Instant::now() >= next_tick {
            mix.tick();
            next_tick = Instant::now() + TICK;
        }
        while let Ok(envelope) = events.try_recv() {
            if let Event::SourceEnded { .. } = envelope.event {
                run.ended += 1;
                let now = (Instant::now(), arrivals.frames.load(Ordering::Relaxed));
                match mark.replace(now) {
                    Some((at, frames)) => {
                        run.per_pass.push(now.1 - frames);
                        run.lengths_ms.push((now.0 - at).as_millis() as u64);
                    }
                    // Measured from the first end on: the first pass carries
                    // the start up.
                    None => {
                        arrivals.reset();
                        let slot = mix.sources.iter().find(|s| s.input.id == id).unwrap();
                        run.decoders = slot
                            .input
                            .pipeline
                            .iterate_recurse()
                            .into_iter()
                            .flatten()
                            .filter_map(|e| e.factory())
                            .filter(|f| f.metadata("klass").is_some_and(|k| k.contains("Decoder/Video")))
                            .map(|f| f.name().to_string())
                            .collect();
                        if let Some(aligner) = &slot.aligner {
                            aligner.tiles.each(|pad| tile.watch(pad));
                        }
                    }
                }
            }
        }
        let state = mix.sources.iter().find(|s| s.input.id == id).map(|s| s.input.observed_state());
        if live && state != Some(SourceState::Live) {
            run.left_live.extend(state.filter(|s| run.left_live.last() != Some(s)));
        }
        live |= state == Some(SourceState::Live);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    mix.shutdown();
    Some((run, Seen { programme: arrivals, tile }))
}

fn check(secs: u32, fps: u64, passes: usize, mosaic: bool, run: &Passes, seen: &Seen) {
    let longest = seen.programme.longest_ms.load(Ordering::Relaxed);
    let tile = seen.tile.longest_ms.load(Ordering::Relaxed);
    let tile_frames = seen.tile.frames.load(Ordering::Relaxed);
    println!(
        "{secs} s clip through {:?}: {} ends, frames per pass {:?}, pass lengths {:?} ms, longest gap {longest} ms, \
         tile {tile_frames} frames with longest gap {tile} ms",
        run.decoders, run.ended, run.per_pass, run.lengths_ms
    );
    assert!(
        run.per_pass.len() >= passes,
        "a {secs} s clip went round {} times in {} s, not {passes}: frames per pass {:?}, pass lengths {:?} ms",
        run.per_pass.len(),
        secs as usize * (passes + 1) + 4,
        run.per_pass,
        run.lengths_ms
    );
    let want = (secs as u64 * fps) * 9 / 10;
    for (n, frames) in run.per_pass.iter().enumerate() {
        assert!(*frames >= want, "pass {} put {frames} frames on programme, not {want}: {:?}", n + 2, run.per_pass);
    }
    for (n, ms) in run.lengths_ms.iter().enumerate() {
        assert!(
            *ms < secs as u64 * 1000 + 1000,
            "pass {} took {ms} ms for a {secs} s clip: {:?}",
            n + 2,
            run.lengths_ms
        );
    }
    assert!(longest < 1000, "the programme stood {longest} ms on one picture of the clip while it repeated");
    if mosaic {
        assert!(tile_frames > secs as u64 * passes as u64 * 10, "the mosaic tile got {tile_frames} frames");
        assert!(tile < 1000, "the mosaic tile stood {tile} ms on one picture of the clip while it repeated");
    }
    assert!(run.left_live.is_empty(), "the clip left live while it repeated: {:?}", run.left_live);
    assert!(!run.restarted, "the clip was restarted rather than seeked");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_six_second_clip_set_to_repeat_plays_every_pass() {
    let setup = Setup { mp4: false, mosaic: false };
    let Some((run, seen)) = go_round("six", 6, 4, setup).await else { return };
    check(6, 25, 4, false, &run, &seen);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_six_second_clip_set_to_repeat_with_the_mosaic_up_plays_every_pass() {
    let setup = Setup { mp4: false, mosaic: true };
    let Some((run, seen)) = go_round("six-mosaic", 6, 4, setup).await else { return };
    check(6, 25, 4, true, &run, &seen);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_six_second_mp4_set_to_repeat_with_the_mosaic_up_plays_every_pass() {
    let setup = Setup { mp4: true, mosaic: true };
    let Some((run, seen)) = go_round("six-mp4", 6, 4, setup).await else { return };
    check(6, 30, 4, true, &run, &seen);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fifteen_second_mp4_set_to_repeat_with_the_mosaic_up_plays_every_pass() {
    let setup = Setup { mp4: true, mosaic: true };
    let Some((run, seen)) = go_round("fifteen-mp4", 15, 4, setup).await else { return };
    check(15, 30, 4, true, &run, &seen);
}
