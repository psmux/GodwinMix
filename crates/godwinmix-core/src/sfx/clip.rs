//! A pad's file read once into raw audio at the programme's format, and kept.
//!
//! Reading runs its own small pipeline (`filesrc ! decodebin ! audioconvert
//! ! audioresample ! appsink`) on the caller's blocking worker. The programme
//! never sees a decoder: a play pushes the buffers kept here, so firing a pad
//! costs an `appsrc` and an audiomixer pad and nothing else.

use anyhow::{anyhow, bail, Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime};

/// The longest sound a pad keeps. A pad is a one shot, not a music bed; a
/// longer file is cut here, and an audio file source is the tool for it.
pub const MAX_LENGTH: Duration = Duration::from_secs(120);

/// How long reading a file may take before it is given up.
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// A file read into buffers stamped from zero.
pub struct Clip {
    pub caps: gst::Caps,
    pub buffers: Vec<gst::Buffer>,
    pub duration: gst::ClockTime,
}

type Key = (PathBuf, String);
type Cache = Mutex<HashMap<Key, (Option<SystemTime>, Arc<Clip>)>>;

fn cache() -> &'static Cache {
    static CACHE: OnceLock<Cache> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The file at `caps`, read now or kept from before. Blocking.
pub fn load(path: &Path, caps: &gst::Caps) -> Result<Arc<Clip>> {
    let key = (path.to_path_buf(), caps.to_string());
    let stamp = modified(path);
    if let Some((when, clip)) = cache().lock().get(&key) {
        if *when == stamp {
            return Ok(clip.clone());
        }
    }
    let clip = Arc::new(read(path, caps)?);
    cache().lock().insert(key, (stamp, clip.clone()));
    Ok(clip)
}

/// Drop what is kept for a file that was deleted or replaced.
pub fn forget(path: &Path) {
    cache().lock().retain(|(p, _), _| p != path);
}

fn reader(path: &Path, caps: &gst::Caps) -> Result<(gst::Pipeline, gst_app::AppSink)> {
    let launch = "filesrc name=src ! decodebin ! audioconvert ! audioresample ! capsfilter name=caps ! appsink name=sink sync=false";
    let pipeline = gst::parse::launch(launch)?.downcast::<gst::Pipeline>().map_err(|_| anyhow!("the reader is not a pipeline"))?;
    let by_name = |n: &str| pipeline.by_name(n).ok_or_else(|| anyhow!("the reader has no {n}"));
    by_name("src")?.set_property("location", path.to_string_lossy().to_string());
    by_name("caps")?.set_property("caps", caps);
    let sink = by_name("sink")?.downcast::<gst_app::AppSink>().map_err(|_| anyhow!("sink is not an appsink"))?;
    Ok((pipeline, sink))
}

/// Read the whole file, restamping every buffer from its sample count so a
/// play can lay them end to end without a gap.
fn read(path: &Path, caps: &gst::Caps) -> Result<Clip> {
    let info = gstreamer_audio::AudioInfo::from_caps(caps).context("the programme's audio caps")?;
    let bpf = info.bpf() as u64;
    let rate = info.rate() as u64;
    let (pipeline, sink) = reader(path, caps)?;
    pipeline.set_state(gst::State::Playing).context("starting the reader")?;
    let started = std::time::Instant::now();
    let limit = MAX_LENGTH.as_nanos() as u64;
    let mut buffers = Vec::new();
    let mut samples = 0u64;
    let outcome = loop {
        if started.elapsed() > READ_TIMEOUT {
            break Err(anyhow!("reading {} took over {}s", path.display(), READ_TIMEOUT.as_secs()));
        }
        if let Some(err) = bus_error(&pipeline) {
            break Err(err);
        }
        let Some(sample) = sink.try_pull_sample(gst::ClockTime::from_mseconds(200)) else {
            if sink.is_eos() {
                break Ok(());
            }
            continue;
        };
        let Some(buf) = sample.buffer() else { continue };
        let mut buf = buf.copy();
        let n = buf.size() as u64 / bpf;
        {
            let b = buf.make_mut();
            b.set_pts(gst::ClockTime::from_nseconds(samples * 1_000_000_000 / rate));
            b.set_duration(gst::ClockTime::from_nseconds(n * 1_000_000_000 / rate));
        }
        buffers.push(buf);
        samples += n;
        if samples * 1_000_000_000 / rate >= limit {
            break Ok(());
        }
    };
    let _ = pipeline.set_state(gst::State::Null);
    outcome?;
    if buffers.is_empty() {
        bail!("{} has no sound in it", path.display());
    }
    Ok(Clip { caps: caps.clone(), buffers, duration: gst::ClockTime::from_nseconds(samples * 1_000_000_000 / rate) })
}

fn bus_error(pipeline: &gst::Pipeline) -> Option<anyhow::Error> {
    let bus = pipeline.bus()?;
    while let Some(msg) = bus.pop_filtered(&[gst::MessageType::Error]) {
        if let gst::MessageView::Error(e) = msg.view() {
            return Some(anyhow!("this file cannot be read as sound: {}", e.error()));
        }
    }
    None
}
