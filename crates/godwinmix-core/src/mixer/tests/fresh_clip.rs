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

/// A 1080p30 H.264 MP4 with AAC sound, `secs` long, the kind of file of the
/// report, or `None` where this GStreamer cannot write one.
fn write_mp4(name: &str, secs: u32) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("gmx-fresh-clip-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("clip.mp4");
    let desc = format!(
        "videotestsrc num-buffers={} pattern=ball ! video/x-raw,width=1920,height=1080,framerate=30/1 ! \
         x264enc speed-preset=ultrafast key-int-max=60 ! h264parse ! mp4mux name=m ! filesink location=\"{}\" \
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
            // The queue's own pad offset as well: a source moved on the
            // timeline is moved there (`mixer::catch_up`).
            .map(|t| t.nseconds() as i64 + pad.offset() + pads.offset());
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

/// How long the first picture is held back from the clip's segment.
const HOLD: Duration = Duration::from_millis(800);

/// Hold the first buffer into `tee` for `hold`, on its streaming thread.
fn hold_first_frame(source: &gst::Pipeline, tee: &str, hold: Duration) {
    let tee = source.by_name(tee).expect("the source's video tee");
    let held = std::sync::atomic::AtomicBool::new(false);
    tee.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        if !held.swap(true, Ordering::Relaxed) {
            std::thread::sleep(hold);
        }
        gst::PadProbeReturn::Ok
    });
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

/// Added to a programme that has been up a while and taken at once, with its
/// first picture coming most of a second after its segment, the clip's first
/// frames reach the compositor before they are due, the first of them being
/// the clip's own first frame.
#[tokio::test(flavor = "multi_thread")]
async fn a_clip_taken_as_it_is_added_is_on_time_from_its_first_frame() {
    let _ = gst::init();
    let Some(path) = write_mp4("on-time", 5).or_else(|| super::clip_end::write_clip("fresh")) else {
        println!("skipping: could not write a test clip");
        return;
    };
    // The canvas and the graphics of a default install: the first frame's
    // decode and upload are what make it late.
    let mut cfg = programme_config(crate::config::Accel::Auto);
    cfg.canvas.width = 1920;
    cfg.canvas.height = 1080;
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
    // The first picture comes a while after the clip's segment, as it does in
    // the app: a hardware decoder opening, a 1080p frame uploaded, the mosaic
    // giving the new source its tile. Here it is held for HOLD, so the test
    // does not depend on how fast this machine is.
    hold_first_frame(&slot.input.pipeline, "clip-vtee", HOLD);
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

/// When a buffer last left each src pad in `bin` and its children, by pad.
type LastPass = Arc<parking_lot::Mutex<std::collections::BTreeMap<String, Instant>>>;

fn watch_every_pad(bin: &gst::Bin, seen: &LastPass) {
    for el in bin.iterate_recurse().into_iter().flatten() {
        for pad in el.src_pads() {
            let name = format!("{}.{}", el.name(), pad.name());
            let seen = seen.clone();
            pad.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
                seen.lock().insert(name.clone(), Instant::now());
                gst::PadProbeReturn::Ok
            });
        }
    }
}

/// Every queue in `bin` and its children with its fill, for a failure message.
fn queue_levels(bin: &gst::Bin, out: &mut String) {
    for el in bin.children() {
        let factory = el.factory().map(|f| f.name().to_string()).unwrap_or_default();
        if factory == "queue" || factory == "queue2" {
            out.push_str(&format!(
                "  {} {} buffers {} ms\n",
                el.name(),
                el.property::<u32>("current-level-buffers"),
                el.property::<u64>("current-level-time") / 1_000_000
            ));
        }
        if factory == "multiqueue" {
            for pad in el.src_pads() {
                out.push_str(&format!("  {}.{} last flow {:?}\n", el.name(), pad.name(), pad.last_flow_result()));
            }
        }
        if let Some(child) = el.downcast_ref::<gst::Bin>() {
            queue_levels(child, out);
        }
    }
}

/// The second half of the report: the same clip was judged stalled about
/// three seconds after the take, or at core start, though its picture never
/// stopped. Both are the moment a page opens the mosaic and the Studio
/// preview and the clip gets its tile, which made its decoder wait for the
/// programme branch to drain (`gstutil::hold_reconfigure`).
#[tokio::test(flavor = "multi_thread")]
async fn a_clip_taken_as_it_is_added_is_never_judged_stalled() {
    let _ = gst::init();
    let Some(path) = std::env::var("GMX_FRESH_CLIP").ok().map(std::path::PathBuf::from).or_else(|| write_mp4("stall", 20)) else {
        println!("skipping: could not write a test clip");
        return;
    };
    // The canvas and the graphics of a default install: the first frame's
    // decode and upload are what make it late.
    let mut cfg = programme_config(crate::config::Accel::Auto);
    cfg.canvas.width = 1920;
    cfg.canvas.height = 1080;
    cfg.multiview = crate::config::MultiviewConfig { width: 640, height: 360, fps: 25, linger_secs: 0, ..Default::default() };
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    run(&mut mix, &mut cmds, &mut bus, 2.0).await;

    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    // Playing for a while first, so every queue on its way is full, and then
    // watched: the mosaic and the preview give the source its tile then.
    run(&mut mix, &mut cmds, &mut bus, 4.0).await;
    let passes: LastPass = Default::default();
    {
        let slot = mix.sources.iter().find(|s| s.input.id == id).unwrap();
        watch_every_pad(slot.input.pipeline.upcast_ref(), &passes);
    }
    let mv = mix.multiview_handle();
    let _mosaic = mv.subscribe(crate::multiview::MultiviewRequest { fps: 25, width: 640 });
    let _preview = mv.subscribe_preview(crate::multiview::PreviewRequest { fps: 25, width: 640, full: false });
    let mut stalled = None;
    // The longest the clip's picture went without a frame crossing to the
    // programme, once it had started, and when.
    let mut idle = (0, 0.0);
    let start = Instant::now();
    let until = start + Duration::from_secs(10);
    while Instant::now() < until && stalled.is_none() {
        run(&mut mix, &mut cmds, &mut bus, 0.05).await;
        let slot = mix.sources.iter().find(|s| s.input.id == id).unwrap();
        let now = slot.input.health.video_idle_ms().unwrap_or(0);
        if now > idle.0 {
            idle = (now, start.elapsed().as_secs_f64());
        }
        if slot.input.observed_state() == SourceState::Stalled {
            let mut levels = String::new();
            queue_levels(slot.input.pipeline.upcast_ref(), &mut levels);
            queue_levels(mix.program.upcast_ref(), &mut levels);
            for (pad, at) in passes.lock().iter() {
                levels.push_str(&format!("  {pad} last buffer {} ms ago\n", at.elapsed().as_millis()));
            }
            stalled = Some(levels);
        }
    }
    mix.shutdown();
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    eprintln!("longest without a frame: {} ms, {:.1} s after the take", idle.0, idle.1);
    if let Some(levels) = stalled {
        panic!("a clip that was playing was judged stalled; its queues:\n{levels}");
    }
    // A clip pushes a frame every 33 ms; half the stall timeout is a gap no
    // busy runner makes, and one the programme would show as a freeze.
    let slack = crate::plugin::harness::timing_slack();
    assert!(
        (idle.0 as f64) < 1000.0 * slack,
        "the clip sent no picture to the programme for {} ms, {:.1} s after the take",
        idle.0,
        idle.1
    );
}
