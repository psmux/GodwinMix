//! A clip held on its last frame, then the preview and the mosaic built
//! again at another shape: both must come back with the held frame, not
//! dark. Seen on the released 0.3.37: a second client asked the preview at
//! another size and rate while a clip was held, and the rebuilt preview was
//! black.

use super::*;
use crate::multiview::{MultiviewRequest, MultiviewSubscription, PreviewRequest, PreviewSubscription};

/// A three second clip of colour bars, so a dark frame cannot pass for it.
fn write_bars(name: &str) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("gmx-held-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("bars.avi");
    let desc = format!(
        "videotestsrc num-buffers=75 pattern=smpte ! video/x-raw,width=320,height=180,framerate=25/1 ! jpegenc ! \
         avimux name=m ! filesink location=\"{}\" \
         audiotestsrc num-buffers=130 samplesperbuffer=1024 ! audio/x-raw,format=S16LE,rate=44100,channels=2 ! m.",
        path.display().to_string().replace('\\', "/")
    );
    let pipeline = gst::parse::launch(&desc).ok()?;
    pipeline.set_state(gst::State::Playing).ok()?;
    let done = pipeline.bus()?.timed_pop_filtered(
        gst::ClockTime::from_seconds(20),
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    let _ = pipeline.set_state(gst::State::Null);
    done.filter(|m| m.type_() == gst::MessageType::Eos).map(|_| path)
}

/// The share of pixels with a clear colour in them: most of a frame of bars,
/// none of a black one.
fn colourful(jpeg: &[u8]) -> f64 {
    let img = crate::snapshot::decode_jpeg(jpeg).unwrap();
    let n = img.pixels().filter(|p| p.0.iter().max().unwrap() - p.0.iter().min().unwrap() > 60).count();
    n as f64 / (img.width() * img.height()) as f64
}

async fn take_latest_preview(sub: &mut PreviewSubscription) -> Option<Arc<[u8]>> {
    let mut last = None;
    loop {
        match tokio::time::timeout(Duration::ZERO, sub.recv()).await.ok() {
            Some(Ok(jpeg)) => last = Some(jpeg),
            Some(Err(broadcast::error::RecvError::Lagged(_))) => continue,
            _ => return last,
        }
    }
}

async fn take_latest_mosaic(sub: &mut MultiviewSubscription) -> Option<Arc<[u8]>> {
    let mut last = None;
    loop {
        match tokio::time::timeout(Duration::ZERO, sub.recv()).await.ok() {
            Some(Ok(jpeg)) => last = Some(jpeg),
            Some(Err(broadcast::error::RecvError::Lagged(_))) => continue,
            _ => return last,
        }
    }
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

/// How colourful the newest frame of each view is.
struct Seen {
    preview: f64,
    mosaic: f64,
}

#[allow(clippy::too_many_arguments)]
async fn run_for(
    mix: &mut Mixer,
    cmds: &mut mpsc::Receiver<Command>,
    bus: &mut mpsc::Receiver<BusEvent>,
    tick: &mut Instant,
    secs: f64,
    preview: &mut PreviewSubscription,
    mosaic: &mut MultiviewSubscription,
    cell: &crate::multiview::preview::Cell,
) -> Seen {
    let until = Instant::now() + Duration::from_secs_f64(secs * crate::plugin::harness::timing_slack());
    let mut seen = Seen { preview: -1.0, mosaic: -1.0 };
    let mut built = mix.multiview_handle().preview_built();
    while Instant::now() < until {
        pump(mix, cmds, bus, tick).await;
        // A rebuilt preview starts with no cells: the studio sends them again
        // when it sees the new one, and so does this.
        let now = mix.multiview_handle().preview_built();
        if now.is_some() && now != built {
            built = now;
            mix.set_preview_cells(vec![cell.clone()]);
        }
        if let Some(j) = take_latest_preview(preview).await {
            seen.preview = colourful(&j);
        }
        if let Some(j) = take_latest_mosaic(mosaic).await {
            seen.mosaic = colourful(&j);
        }
    }
    seen
}

#[tokio::test(flavor = "multi_thread")]
async fn a_held_clip_shows_its_last_frame_in_a_preview_and_mosaic_built_again() {
    let _ = gst::init();
    let Some(path) = write_bars("rebuild") else {
        println!("skipping: could not write a test clip with jpegenc and avimux");
        return;
    };
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.multiview.enabled = true;
    cfg.multiview.width = 320;
    cfg.multiview.height = 180;
    cfg.multiview.fps = 8;
    cfg.multiview.linger_secs = 0;
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let mut events = mix.events.subscribe();
    let mv = mix.multiview_handle();
    let mut mosaic = mv.subscribe(MultiviewRequest { fps: 8, width: 320 });
    let mut preview = mv.subscribe_preview(PreviewRequest { fps: 8, width: 320, full: false });
    let cell = crate::multiview::preview::Cell {
        source: id.clone(), x: 0, y: 0, width: 320, height: 180, alpha: 1.0, rotation: 0.0,
        crop: (0.0, 0.0, 0.0, 0.0), sizing: Default::default(), filters: vec![],
    };
    let mut tick = Instant::now();

    // Play the clip to its end and let it rest there.
    let start = Instant::now();
    let mut ended = false;
    let mut built = None;
    while !ended && start.elapsed() < Duration::from_secs(10) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
        let now = mv.preview_built();
        if now.is_some() && now != built {
            built = now;
            mix.set_preview_cells(vec![cell.clone()]);
        }
        while let Ok(envelope) = events.try_recv() {
            ended |= matches!(envelope.event, Event::SourceEnded { .. });
        }
    }
    assert!(ended, "the clip never came to its end");
    let held = run_for(&mut mix, &mut cmds, &mut bus, &mut tick, 2.0, &mut preview, &mut mosaic, &cell).await;

    // Other clients ask both at other shapes, one after another: each time
    // both are built again. Whether a rebuilt compositor starts before or
    // after the held frame reaches it is a race, so it is run three times.
    let mut kept = Vec::new();
    let mut rebuilt = Vec::new();
    for (fps, width, mosaic_fps) in [(10, 640, 12), (15, 800, 15), (20, 960, 20)] {
        let mut p = mv.subscribe_preview(PreviewRequest { fps, width, full: false });
        let mut m = mv.subscribe(MultiviewRequest { fps: mosaic_fps, width: 320 });
        let _ = run_for(&mut mix, &mut cmds, &mut bus, &mut tick, 1.0, &mut p, &mut m, &cell).await;
        let seen = run_for(&mut mix, &mut cmds, &mut bus, &mut tick, 2.0, &mut p, &mut m, &cell).await;
        rebuilt.push((fps, mv.preview_built(), seen));
        kept.push((p, m));
    }
    drop((preview, mosaic, kept));
    mix.shutdown();
    let _ = std::fs::remove_dir_all(path.parent().unwrap());

    assert!(held.preview > 0.3, "the held clip was not in the preview before the rebuild: {}", held.preview);
    assert!(held.mosaic > 0.05, "the held clip was not in the mosaic before the rebuild: {}", held.mosaic);
    for (fps, shape, seen) in &rebuilt {
        assert!(shape.is_some_and(|s| s.fps == *fps), "the preview was not built again at {fps} fps: {shape:?}");
        assert!(seen.preview > 0.3, "the preview rebuilt at {fps} fps is dark where the held clip is: {}", seen.preview);
        assert!(seen.mosaic > 0.05, "the mosaic rebuilt with it is dark where the held clip is: {}", seen.mosaic);
    }
}

