//! Exploratory: queue levels in the programme pipeline across a seek.

use super::*;
use crate::multiview::{MultiviewRequest, PreviewRequest};
use parking_lot::Mutex as PMutex;

pub(super) type Probe = Arc<PMutex<Option<i64>>>;

pub(super) fn write_h264(name: &str, secs: u32) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("gmx-seek-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("clip.mp4");
    let frames = secs * 30;
    let samples = secs * 44100 / 1024 + 1;
    let desc = format!(
        "videotestsrc num-buffers={frames} pattern=ball ! video/x-raw,width=640,height=360,framerate=30/1 ! \
         timeoverlay font-desc=\"Sans 40\" ! x264enc speed-preset=ultrafast key-int-max=30 bframes=2 ! \
         h264parse ! mp4mux name=m faststart=true ! filesink location=\"{}\" \
         audiotestsrc num-buffers={samples} samplesperbuffer=1024 ! audio/x-raw,rate=44100,channels=2 ! \
         audioconvert ! avenc_aac ! aacparse ! m.",
        path.display().to_string().replace('\\', "/")
    );
    let pipeline = gst::parse::launch(&desc).map_err(|e| eprintln!("{e}")).ok()?;
    pipeline.set_state(gst::State::Playing).ok()?;
    let done = pipeline.bus()?.timed_pop_filtered(
        gst::ClockTime::from_seconds(60),
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    let _ = pipeline.set_state(gst::State::Null);
    done.filter(|m| m.type_() == gst::MessageType::Eos).map(|_| path)
}

fn queues(pipeline: &gst::Pipeline) -> Vec<gst::Element> {
    pipeline
        .iterate_recurse()
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.factory().is_some_and(|f| f.name() == "queue"))
        .collect()
}

/// What reaches the compositor from the slots once `armed` is set: frames
/// whose position in the clip is before `before_ms`, and when the first frame
/// at or past it came, in milliseconds after `armed` was set.
struct Drawn {
    old: Arc<std::sync::atomic::AtomicU64>,
    first_new_ms: Arc<std::sync::atomic::AtomicU64>,
}

fn watch_slots(vmix: &gst::Element, before_ms: u64, armed: Arc<PMutex<Option<Instant>>>) -> Drawn {
    let drawn = Drawn {
        old: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        first_new_ms: Arc::new(std::sync::atomic::AtomicU64::new(u64::MAX)),
    };
    for pad in vmix.sink_pads() {
        let Some(peer) = pad.peer() else { continue };
        if !peer.parent_element().is_some_and(|e| e.name().starts_with("slot-flip")) {
            continue;
        }
        let (old, first, armed) = (drawn.old.clone(), drawn.first_new_ms.clone(), armed.clone());
        peer.add_probe(gst::PadProbeType::BUFFER, move |_, info| {
            let Some(gst::PadProbeData::Buffer(b)) = &info.data else { return gst::PadProbeReturn::Ok };
            let (Some(since), Some(pts)) = (*armed.lock(), b.pts()) else { return gst::PadProbeReturn::Ok };
            if pts.mseconds() < before_ms {
                old.fetch_add(1, Ordering::SeqCst);
            } else {
                first.fetch_min(since.elapsed().as_millis() as u64, Ordering::SeqCst);
            }
            gst::PadProbeReturn::Ok
        });
    }
    drawn
}

/// A seek on a clip that is on air, as a user on a Windows laptop did it: the
/// clip plays, the scrubber moves it on, and the programme carries on from
/// the new position.
///
/// The seek flushes the clip's own pipeline, and the flush crosses into the
/// programme as far as the source's branch queue, `pgm-vq`, where it stops so
/// that no flush reaches a compositor pad on air. Below that queue each slot
/// queue was still holding a second of frames timed on the clip's old
/// timeline. The frames of the new position queued up behind them with
/// running times from zero again, so the slot queue read its level as 0 ms,
/// filled to its byte backstop (60 frames, 186 MB at 1080p, the warning in
/// the report), and the programme went on showing the old position for that
/// second before it jumped.
#[tokio::test(flavor = "multi_thread")]
async fn a_seek_leaves_nothing_of_the_old_position_below_the_branch() {
    let _ = gst::init();
    let Some(path) = write_h264("seek", 12) else {
        println!("skipping: could not write an H.264 clip (x264enc, mp4mux)");
        return;
    };
    let cfg = programme_config(crate::config::Accel::Software);
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let vmix = by_name(&mix.program, "vmix").expect("vmix");
    let armed = Arc::new(PMutex::new(None));
    let drawn = watch_slots(&vmix, 5500, armed.clone());
    let mut tick = Instant::now();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
    }
    *armed.lock() = Some(Instant::now());
    let moved = mix.seek(&id, 6000);
    let mut held = Vec::new();
    let after = Instant::now();
    while after.elapsed() < Duration::from_secs(2) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
        for q in queues(&mix.program) {
            if q.name().starts_with("slot-q") && crate::gstutil::backstop::held_by_backstop(&q) {
                held.push(format!(
                    "{} {} frames at {} ms after {} ms",
                    q.name(),
                    q.property::<u32>("current-level-buffers"),
                    q.property::<u64>("current-level-time") / 1_000_000,
                    after.elapsed().as_millis()
                ));
            }
        }
    }
    let old = drawn.old.load(Ordering::SeqCst);
    let first_new = drawn.first_new_ms.load(Ordering::SeqCst);
    mix.shutdown();
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    eprintln!("after the seek: {} backstop samples, {old} old frames drawn, new position first drawn at {first_new} ms", held.len());
    assert!(matches!(moved, SeekOutcome::Moved(_)), "the seek did not move the clip: {moved:?}");
    assert!(held.is_empty(), "a slot queue filled by its backstop after the seek: {:?}", &held[..held.len().min(3)]);
    // One frame may be on its way into the compositor when the seek lands.
    assert!(old <= 2, "{old} frames of the old position reached the compositor after the seek");
    // On 0.3.37 the new position waited behind the old one: about a second
    // here, and on a Windows laptop decoding 1080p the programme stayed on the
    // old position for up to five seconds while Preview had moved.
    assert!(first_new < 400, "the new position first reached the compositor {first_new} ms after the seek");
}


/// Write into `out` the latest (running time less presentation time) of the
/// frames leaving `pad`, plus `extra`'s pad offset: where on the shared clock
/// a frame of the clip is due.
pub(super) fn placement(pad: &gst::Pad, extra: gst::Pad, out: Probe) {
    pad.add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
        let Some(gst::PadProbeData::Buffer(b)) = &info.data else { return gst::PadProbeReturn::Ok };
        let seg = pad.sticky_event::<gst::event::Segment>(0);
        if let (Some(seg), Some(pts)) = (seg, b.pts()) {
            if let Some(rt) = seg.segment().downcast_ref::<gst::ClockTime>().and_then(|s| s.to_running_time_full(pts)) {
                let rt = match rt {
                    gst::Signed::Positive(t) => t.nseconds() as i64,
                    gst::Signed::Negative(t) => -(t.nseconds() as i64),
                };
                *out.lock() = Some(rt + pad.offset() + extra.offset() - pts.nseconds() as i64);
            }
        }
        gst::PadProbeReturn::Ok
    });
}

/// How late on the clock `comp` pushes its frames, the latest one.
pub(super) fn lateness(comp: &gst::Element) -> Probe {
    let out = Arc::new(PMutex::new(None));
    let o = out.clone();
    let pad = comp.static_pad("src").unwrap();
    let el = comp.clone();
    pad.add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
        let Some(gst::PadProbeData::Buffer(b)) = &info.data else { return gst::PadProbeReturn::Ok };
        let (Some(clock), Some(base)) = (el.clock(), el.base_time()) else { return gst::PadProbeReturn::Ok };
        let now = clock.time().nseconds() as i64 - base.nseconds() as i64;
        let seg = pad.sticky_event::<gst::event::Segment>(0);
        if let (Some(seg), Some(pts)) = (seg, b.pts()) {
            if let Some(rt) = seg.segment().downcast_ref::<gst::ClockTime>().and_then(|s| s.to_running_time(pts)) {
                *o.lock() = Some(now - rt.nseconds() as i64);
            }
        }
        gst::PadProbeReturn::Ok
    });
    out
}

pub(super) fn by_name(pipeline: &gst::Pipeline, name: &str) -> Option<gst::Element> {
    pipeline.iterate_recurse().into_iter().filter_map(|e| e.ok()).find(|e| e.name() == name)
}

/// Where on the clock `comp` draws the clip: the programme's slots, or the
/// preview's slots, whichever of them carries it.
pub(super) fn clip_placement(comp: &gst::Element) -> Probe {
    let out: Probe = Arc::new(PMutex::new(None));
    for pad in comp.sink_pads() {
        let Some(peer) = pad.peer() else { continue };
        let name = peer.parent_element().map(|e| e.name().to_string()).unwrap_or_default();
        if name.starts_with("slot-flip") || name.starts_with("pv-flip-clip") {
            placement(&peer, pad.clone(), out.clone());
        }
    }
    out
}

pub(super) fn has_clip_pad(comp: &gst::Element) -> bool {
    comp.sink_pads().iter().filter_map(|p| p.peer()?.parent_element()).any(|e| e.name().starts_with("pv-flip-clip"))
}

pub(super) async fn pump(mix: &mut Mixer, cmds: &mut mpsc::Receiver<Command>, bus: &mut mpsc::Receiver<BusEvent>, tick: &mut Instant) {
    while let Ok(ev) = bus.try_recv() {
        let _ = mix.handle(Command::Bus(ev));
    }
    while let Ok(cmd) = cmds.try_recv() {
        let _ = mix.handle(cmd);
    }
    if Instant::now() >= *tick {
        mix.tick();
        *tick = Instant::now() + TICK;
    }
    tokio::time::sleep(Duration::from_millis(10)).await;
}

/// The report: Preview about 1.2 s ahead of Programme for the same scene after
/// the preview compositor was rebuilt, in the minutes after a seek. On the
/// released 0.3.37 Windows build the gap followed the seek (Programme held the
/// old position for seconds, the fault the test above is for) and a rebuild on
/// its own added none. This keeps it that way: after a seek and a rebuild the
/// preview compositor places the clip exactly where the programme's does, and
/// pushes each frame within a few frames of its time, as the programme does.
#[tokio::test(flavor = "multi_thread")]
async fn a_rebuilt_preview_stays_on_the_programme_timeline_after_a_seek() {
    let _ = gst::init();
    let Some(path) = write_h264("pvw", 20) else {
        println!("skipping: could not write an H.264 clip (x264enc, mp4mux)");
        return;
    };
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.multiview.enabled = true;
    cfg.multiview.width = 320;
    cfg.multiview.height = 180;
    cfg.multiview.fps = 25;
    cfg.multiview.linger_secs = 0;
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    let start = Instant::now();
    let mut tick = Instant::now();
    // Added once the programme has been up a while, so its shift is not zero.
    while start.elapsed() < Duration::from_secs(2) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
    }
    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let mv = mix.multiview_handle();
    let _mosaic = mv.subscribe(MultiviewRequest { fps: 25, width: 320 });
    let first = mv.subscribe_preview(PreviewRequest { fps: 25, width: 320, full: false });
    let cell = crate::multiview::preview::Cell {
        source: id.clone(), x: 0, y: 0, width: 320, height: 180, alpha: 1.0, rotation: 0.0,
        crop: (0.0, 0.0, 0.0, 0.0), sizing: Default::default(), filters: vec![],
    };
    let vmix = by_name(&mix.program, "vmix").expect("vmix");
    let programme = clip_placement(&vmix);
    let programme_late = lateness(&vmix);
    let (mut celled, mut seeked, mut second) = (false, false, None);
    let mut preview: Option<(gst::Element, Option<Probe>, Probe)> = None;
    let mut seen = Vec::new();
    while start.elapsed() < Duration::from_secs(14) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
        if !celled && mv.preview_built().is_some() {
            celled = true;
            mix.set_preview_cells(vec![cell.clone()]);
        }
        if !seeked && start.elapsed() > Duration::from_secs(5) {
            seeked = true;
            assert!(matches!(mix.seek(&id, 8000), SeekOutcome::Moved(_)), "the seek did not move the clip");
        }
        // The rebuild: a client asks for the preview at another rate.
        if second.is_none() && start.elapsed() > Duration::from_secs(8) {
            second = Some(mv.subscribe_preview(PreviewRequest { fps: 10, width: 320, full: false }));
        }
        let comp = mix.multiview.as_ref().and_then(|m| by_name(m.pipeline(), "pv-comp"));
        if let Some(comp) = comp {
            let stale = preview.as_ref().is_none_or(|(c, ..)| *c != comp);
            if stale && second.is_some() {
                preview = Some((comp.clone(), None, lateness(&comp)));
            }
            // The clip's pad is bound once the compositor is up.
            if let Some((comp, place @ None, _)) = &mut preview {
                if has_clip_pad(comp) {
                    *place = Some(clip_placement(comp));
                }
            }
        }
        if start.elapsed() > Duration::from_secs(11) {
            if let Some((_, Some(place), late)) = &preview {
                let (p, l) = (*place.lock(), *late.lock());
                let (q, k) = (*programme.lock(), *programme_late.lock());
                if let (Some(p), Some(l), Some(q), Some(k)) = (p, l, q, k) {
                    seen.push((p - q, l, k));
                }
            }
        }
    }
    drop((first, second));
    mix.shutdown();
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    assert!(!seen.is_empty(), "the rebuilt preview never drew the clip");
    let frame = 1_000_000_000 / 30;
    for (apart, preview_late, programme_late) in &seen {
        assert!(apart.abs() <= frame, "the rebuilt preview placed the clip {} ms from the programme", apart / 1_000_000);
        assert!(
            (preview_late - programme_late).abs() <= 6 * frame,
            "the rebuilt preview pushed {} ms late against the programme's {} ms",
            preview_late / 1_000_000,
            programme_late / 1_000_000
        );
    }
}
