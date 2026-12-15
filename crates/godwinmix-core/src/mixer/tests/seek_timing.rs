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
