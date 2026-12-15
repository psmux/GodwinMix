//! Exploratory: queue levels in the programme pipeline across a seek.

use super::*;
use crate::multiview::{MultiviewRequest, PreviewRequest};
use parking_lot::Mutex as PMutex;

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


/// The latest (running time less presentation time) of frames leaving `pad`,
/// plus `extra`'s pad offset: where on the shared clock a clip frame is due.
fn placement(pad: &gst::Pad, extra: gst::Pad) -> Arc<PMutex<Option<i64>>> {
    let out = Arc::new(PMutex::new(None));
    let o = out.clone();
    pad.add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
        let Some(gst::PadProbeData::Buffer(b)) = &info.data else { return gst::PadProbeReturn::Ok };
        let seg = pad.sticky_event::<gst::event::Segment>(0);
        if let (Some(seg), Some(pts)) = (seg, b.pts()) {
            if let Some(seg) = seg.segment().downcast_ref::<gst::ClockTime>() {
                if let Some(rt) = seg.to_running_time_full(pts) {
                    let rt = match rt { gst::Signed::Positive(t) => t.nseconds() as i64, gst::Signed::Negative(t) => -(t.nseconds() as i64) };
                    *o.lock() = Some(rt + pad.offset() + extra.offset() - pts.nseconds() as i64);
                }
            }
        }
        gst::PadProbeReturn::Ok
    });
    out
}

/// How late on the clock `comp` pushes its frames, the latest one.
fn lateness(comp: &gst::Element) -> Arc<PMutex<Option<i64>>> {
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

fn by_name(pipeline: &gst::Pipeline, name: &str) -> Option<gst::Element> {
    pipeline.iterate_recurse().into_iter().filter_map(|e| e.ok()).find(|e| e.name() == name)
}

/// Probes on every sink pad of `comp` that is linked, keyed by pad name.
fn placements(comp: &gst::Element) -> Vec<(String, Arc<PMutex<Option<i64>>>)> {
    comp.sink_pads()
        .into_iter()
        .filter_map(|p| Some((p.name().to_string(), placement(&p.peer()?, p.clone()))))
        .collect()
}

async fn pump(mix: &mut Mixer, cmds: &mut mpsc::Receiver<Command>, bus: &mut mpsc::Receiver<BusEvent>, tick: &mut Instant) {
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

type Probe = Arc<PMutex<Option<i64>>>;

#[tokio::test(flavor = "multi_thread")]
async fn explore_preview_against_programme() {
    let _ = gst::init();
    let Some(path) = write_h264("pvw", 30) else {
        println!("skipping: no x264enc");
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
    while start.elapsed() < Duration::from_secs(4) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
    }
    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let mv = mix.multiview_handle();
    let _mosaic = mv.subscribe(MultiviewRequest { fps: 25, width: 320 });
    let mut pvw = Some(mv.subscribe_preview(PreviewRequest { fps: 25, width: 320, full: false }));
    let cell = crate::multiview::preview::Cell {
        source: id.clone(), x: 0, y: 0, width: 320, height: 180, alpha: 1.0, rotation: 0.0,
        crop: (0.0, 0.0, 0.0, 0.0), sizing: Default::default(), filters: vec![],
    };
    let mut next = Instant::now() + Duration::from_secs(1);
    let mut celled = false;
    let mut rebuilt = false;
    let mut seeked = false;
    let mut probes: Vec<(String, gst::Element, Vec<(String, Probe)>, Probe)> = Vec::new();
    let vmix = by_name(&mix.program, "vmix").expect("vmix");
    probes.push(("prog".into(), vmix.clone(), placements(&vmix), lateness(&vmix)));
    while start.elapsed() < Duration::from_secs(24) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
        if !celled && mv.preview_built().is_some() {
            celled = true;
            mix.set_preview_cells(vec![cell.clone()]);
        }
        if !seeked && start.elapsed() > Duration::from_secs(10) {
            seeked = true;
            eprintln!("SEEK {:?}", mix.seek(&id, 15000));
        }
        if !rebuilt && start.elapsed() > Duration::from_secs(15) {
            rebuilt = true;
            pvw = Some(mv.subscribe_preview(PreviewRequest { fps: 10, width: 320, full: false }));
            eprintln!("REBUILD asked at {:?}", start.elapsed());
        }
        if let Some(pipe) = mix.multiview.as_ref().map(|m| m.pipeline().clone()) {
            for name in ["mv-comp", "pv-comp"] {
                let Some(comp) = by_name(&pipe, name) else { continue };
                let linked = comp.sink_pads().iter().filter(|p| p.peer().is_some()).count();
                match probes.iter_mut().find(|p| p.0 == name) {
                    Some(p) if p.1 == comp => {
                        if p.2.len() < linked {
                            p.2 = placements(&comp);
                        }
                    }
                    Some(p) => *p = (name.into(), comp.clone(), placements(&comp), lateness(&comp)),
                    None => probes.push((name.into(), comp.clone(), placements(&comp), lateness(&comp))),
                }
            }
        }
        if Instant::now() >= next {
            next = Instant::now() + Duration::from_millis(500);
            let ms = |v: Option<i64>| v.map(|v| (v / 1_000_000).to_string()).unwrap_or("-".into());
            let mut line = format!("{:>5}ms", start.elapsed().as_millis());
            for (name, _, pads, late) in &probes {
                line += &format!(" | {name} late {}", ms(*late.lock()));
                for (n, p) in pads {
                    line += &format!(" {}:{}", n.trim_start_matches("sink_"), ms(*p.lock()));
                }
            }
            eprintln!("{line}");
        }
    }
    drop(pvw);
    mix.shutdown();
}
