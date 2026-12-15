//! A clip taken to the programme the moment it is added plays from its first
//! frame, on time.
//!
//! The report, from a user on a Windows laptop with a 1080p H.264 MP4: added,
//! made into a scene and taken at once, Programme showed a dark placeholder
//! for about a second, then stood on one frame, then jumped most of a second
//! ahead, and Preview juddered over the same two seconds.
//!
//! Every frame is measured where the branch's queue hands it to the
//! compositor: the programme's running time as it passes, against when it is
//! due there (its running time plus the shift the aligner gave the pad). A
//! frame that passes after it was due is drawn late or not at all, and a run
//! of them is the freeze and the jump.

use super::*;
use std::sync::atomic::AtomicU64;

/// A five second 1080p30 H.264 MP4 with AAC sound, the kind of file of the
/// report, or `None` where this GStreamer cannot write one.
fn write_mp4() -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("gmx-fresh-clip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("clip.mp4");
    let desc = format!(
        "videotestsrc num-buffers=150 pattern=ball ! video/x-raw,width=1920,height=1080,framerate=30/1 ! \
         x264enc speed-preset=ultrafast key-int-max=60 ! h264parse ! mp4mux name=m ! filesink location=\"{}\" \
         audiotestsrc num-buffers=235 samplesperbuffer=1024 ! audio/x-raw,rate=48000,channels=2 ! audioconvert ! \
         avenc_aac ! aacparse ! m.",
        path.display().to_string().replace('\\', "/")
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

/// How late each of the first frames passed, in milliseconds (negative is
/// early), and the stream time of the first one.
#[derive(Default)]
struct Lateness {
    late_ms: parking_lot::Mutex<Vec<i64>>,
    first_pts_ms: AtomicU64,
}

fn watch_lateness(program: &gst::Pipeline, queue: &gst::Element, pads: Arc<crate::plugin::branch::VideoPads>) -> Arc<Lateness> {
    let seen = Arc::new(Lateness { first_pts_ms: AtomicU64::new(u64::MAX), ..Default::default() });
    let (s, program) = (seen.clone(), program.clone());
    queue.static_pad("src").unwrap().add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
        let Some(gst::PadProbeData::Buffer(buffer)) = &info.data else { return gst::PadProbeReturn::Ok };
        let mut late = s.late_ms.lock();
        if late.len() >= 60 {
            return gst::PadProbeReturn::Ok;
        }
        let now = program.clock().and_then(|c| c.time().checked_sub(program.base_time()?));
        let due = pad
            .sticky_event::<gst::event::Segment>(0)
            .and_then(|e| e.segment().downcast_ref::<gst::ClockTime>().and_then(|seg| seg.to_running_time(buffer.pts()?)))
            .map(|t| t.nseconds() as i64 + pads.offset());
        if let (Some(now), Some(due)) = (now, due) {
            if late.is_empty() {
                s.first_pts_ms.store(buffer.pts().map_or(u64::MAX, |p| p.mseconds()), Ordering::Relaxed);
            }
            late.push((now.nseconds() as i64 - due) / 1_000_000);
        }
        gst::PadProbeReturn::Ok
    });
    seen
}

/// The mixer loop by hand, ticks included, for `secs`.
async fn run(mix: &mut Mixer, cmds: &mut mpsc::Receiver<Command>, bus: &mut mpsc::Receiver<BusEvent>, secs: f64) {
    let until = Instant::now() + Duration::from_secs_f64(secs);
    let mut next_tick = Instant::now();
    while Instant::now() < until {
        while let Ok(ev) = bus.try_recv() {
            let _ = mix.handle(Command::Bus(ev));
        }
        while let Ok(cmd) = cmds.try_recv() {
            let _ = mix.handle(cmd);
        }
        if Instant::now() >= next_tick {
            mix.tick();
            next_tick = Instant::now() + TICK;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Added to a programme that has been up a while and taken at once, the clip's
/// first frames reach the compositor before they are due, the first of them
/// being the clip's own first frame.
#[tokio::test(flavor = "multi_thread")]
async fn a_clip_taken_as_it_is_added_is_on_time_from_its_first_frame() {
    let _ = gst::init();
    let Some(path) = write_mp4().or_else(|| super::clip_end::write_clip("fresh")) else {
        println!("skipping: could not write a test clip");
        return;
    };
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.canvas.width = 1280;
    cfg.canvas.height = 720;
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    // A programme some way into its timeline, as any real one is.
    run(&mut mix, &mut cmds, &mut bus, 2.0).await;

    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let slot = mix.sources.iter().find(|s| s.input.id == id).unwrap();
    let seen = watch_lateness(&mix.program, &slot.branch.vq, slot.branch.pads.clone());
    run(&mut mix, &mut cmds, &mut bus, 6.0).await;
    mix.shutdown();
    let _ = std::fs::remove_dir_all(path.parent().unwrap());

    let late = seen.late_ms.lock().clone();
    let first = seen.first_pts_ms.load(Ordering::Relaxed);
    eprintln!("first frame at {first} ms of the clip; lateness of the first frames in ms: {late:?}");
    assert!(late.len() >= 30, "only {} frames of the clip reached the compositor in six seconds", late.len());
    assert!(first <= 40, "the first frame to reach the compositor was {first} ms into the clip, not its first");
    // A frame has 33 ms; the compositor waits out its own latency on top.
    let slack = crate::plugin::harness::timing_slack();
    let worst = late[..30].iter().copied().max().unwrap();
    assert!(
        (worst as f64) < 40.0 * slack,
        "of the clip's first 30 frames the latest reached the compositor {worst} ms after it was due: {:?}",
        &late[..30]
    );
}
