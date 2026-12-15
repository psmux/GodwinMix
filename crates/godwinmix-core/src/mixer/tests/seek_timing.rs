//! Exploratory: queue levels in the programme pipeline across a seek.

use super::*;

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

#[tokio::test(flavor = "multi_thread")]
async fn explore_queue_levels_across_a_seek() {
    let _ = gst::init();
    let Some(path) = write_h264("explore", 12) else {
        println!("skipping: no x264enc");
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
    let start = Instant::now();
    let mut seeked = false;
    let mut next = Instant::now();
    let mut tick = Instant::now();
    while start.elapsed() < Duration::from_secs(9) {
        while let Ok(ev) = bus.try_recv() {
            let _ = mix.handle(Command::Bus(ev));
        }
        while let Ok(cmd) = cmds.try_recv() {
            let _ = mix.handle(cmd);
        }
        if Instant::now() >= tick {
            mix.tick();
            tick = Instant::now() + TICK;
        }
        if !seeked && start.elapsed() > Duration::from_secs(3) {
            seeked = true;
            let out = mix.seek(&id, 6000);
            eprintln!("SEEK at {:?}: {out:?}", start.elapsed());
        }
        if Instant::now() >= next {
            next = Instant::now() + Duration::from_millis(100);
            let mut line = format!("{:>5}ms", start.elapsed().as_millis());
            for q in queues(&mix.program) {
                let n = q.name();
                if !(n.starts_with("slot-q") || n.starts_with("pgm-vq")) {
                    continue;
                }
                let b = q.property::<u32>("current-level-buffers");
                if b == 0 {
                    continue;
                }
                line += &format!(
                    " {n}:{b}f/{}ms{}",
                    q.property::<u64>("current-level-time") / 1_000_000,
                    if crate::gstutil::backstop::held_by_backstop(&q) { "!BACKSTOP" } else { "" }
                );
            }
            eprintln!("{line}");
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    mix.shutdown();
}

use crate::multiview::{MultiviewRequest, PreviewRequest};
use parking_lot::Mutex as PMutex;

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
    let start = Instant::now();
    let mut tick = Instant::now();
    let mut next = Instant::now() + Duration::from_secs(1);
    let mut celled = false;
    let mut rebuilt = false;
    let mut probes: Option<(gst::Element, Vec<(String, Arc<PMutex<Option<i64>>>)>, Arc<PMutex<Option<i64>>>)> = None;
    let vmix = by_name(&mix.program, "vmix").expect("vmix");
    let prog = placements(&vmix);
    let prog_late = lateness(&vmix);
    while start.elapsed() < Duration::from_secs(20) {
        while let Ok(ev) = bus.try_recv() {
            let _ = mix.handle(Command::Bus(ev));
        }
        while let Ok(cmd) = cmds.try_recv() {
            let _ = mix.handle(cmd);
        }
        if Instant::now() >= tick {
            mix.tick();
            tick = Instant::now() + TICK;
        }
        if !celled && mv.preview_built().is_some() {
            celled = true;
            mix.set_preview_cells(vec![cell.clone()]);
        }
        if !rebuilt && start.elapsed() > Duration::from_secs(9) {
            rebuilt = true;
            let again = mv.subscribe_preview(PreviewRequest { fps: 10, width: 320, full: false });
            pvw = Some(again);
            probes = None;
            eprintln!("REBUILD asked at {:?}", start.elapsed());
        }
        let pipe = mix.multiview.as_ref().map(|m| m.pipeline().clone());
        if let Some(pipe) = &pipe {
            let comp = by_name(pipe, "pv-comp");
            let stale = match (&probes, &comp) {
                (Some((c, ..)), Some(now)) => c != now,
                (None, Some(_)) => true,
                _ => false,
            };
            if stale {
                let comp = comp.unwrap();
                probes = Some((comp.clone(), placements(&comp), lateness(&comp)));
            } else if let Some((c, p, l)) = &mut probes {
                // Pads bound after the probes went on.
                if p.len() < c.sink_pads().iter().filter(|p| p.peer().is_some()).count() {
                    *p = placements(c);
                    let _ = l;
                }
            }
        }
        if Instant::now() >= next {
            next = Instant::now() + Duration::from_millis(500);
            let ms = |v: Option<i64>| v.map(|v| (v / 1_000_000).to_string()).unwrap_or("-".into());
            let mut line = format!("{:>5}ms prog late {}", start.elapsed().as_millis(), ms(*prog_late.lock()));
            for (n, p) in &prog {
                if let Some(v) = *p.lock() {
                    line += &format!(" {n}:{}", v / 1_000_000);
                }
            }
            if let Some((_, p, l)) = &probes {
                line += &format!(" | pvw late {}", ms(*l.lock()));
                for (n, p) in p {
                    if let Some(v) = *p.lock() {
                        line += &format!(" {n}:{}", v / 1_000_000);
                    }
                }
            }
            eprintln!("{line}");
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop(pvw);
    mix.shutdown();
}
