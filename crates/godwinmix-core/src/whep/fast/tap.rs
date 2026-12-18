//! The two appsinks that feed a [`Hub`]: one on the video tee, one on the
//! Opus tee. Each callback copies the frame once, stamps it and hands it on
//! without waiting, so a slow viewer never reaches the streaming thread.

use super::{wall_us, Frame, Hub, AUDIO, VIDEO};
use crate::gstutil::make;
use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;
use std::sync::Arc;

/// Hang an appsink for `kind` off `tee` and send what it takes to `hub`.
pub fn tap(pipeline: &gst::Pipeline, tee: &gst::Element, hub: &Arc<Hub>, kind: u8, name: &str) -> Result<gst::Element> {
    let sink = make("appsink", name)?;
    let app = sink.clone().downcast::<gst_app::AppSink>().map_err(|_| anyhow::anyhow!("appsink is not an AppSink"))?;
    app.set_sync(false);
    app.set_async(false);
    app.set_property("enable-last-sample", false);
    app.set_max_buffers(4);
    app.set_drop(true);
    let h = hub.clone();
    app.set_callbacks(
        gst_app::AppSinkCallbacks::builder()
            .new_sample(move |s| {
                if let Ok(sample) = s.pull_sample() {
                    take(&h, kind, &sample);
                }
                Ok(gst::FlowSuccess::Ok)
            })
            .build(),
    );
    pipeline.add(&sink).context("adding the fast mode's appsink")?;
    let pad = tee.request_pad_simple("src_%u").context("the tee gave the fast mode no pad")?;
    pad.link(&sink.static_pad("sink").context("appsink has no sink pad")?).context("linking the fast mode's appsink")?;
    sink.sync_state_with_parent().ok();
    Ok(sink)
}

/// Both taps, on a fresh start: new viewers wait for the next keyframe.
/// Only H.264 is handed to the fast mode; other codecs play over WebRTC.
pub fn taps(pipeline: &gst::Pipeline, encoding: &str, video: &gst::Element, audio: Option<&gst::Element>, hub: &Arc<Hub>, name: &str) -> Result<()> {
    hub.reset();
    hub.set_audio(audio.is_some());
    if encoding != "H264" {
        return Ok(());
    }
    let sink = tap(pipeline, video, hub, VIDEO, &format!("{name}-v"))?;
    // Up the tee to the encoder, as a WebRTC viewer's PLI goes. A stream
    // that arrives encoded ends at its appsrc, which ignores it.
    let weak = sink.downgrade();
    hub.on_no_keyframe(move || {
        if let Some(sink) = weak.upgrade() {
            sink.send_event(gstreamer_video::UpstreamForceKeyUnitEvent::builder().all_headers(true).build());
        }
    });
    if let Some(a) = audio {
        tap(pipeline, a, hub, AUDIO, &format!("{name}-a"))?;
    }
    Ok(())
}

fn take(hub: &Hub, kind: u8, sample: &gst::Sample) {
    let Some(buffer) = sample.buffer() else { return };
    if kind == VIDEO {
        if let Some(s) = sample.caps().and_then(|c| c.structure(0).map(|s| s.to_owned())) {
            if let (Ok(w), Ok(h)) = (s.get::<i32>("width"), s.get::<i32>("height")) {
                hub.set_size(w.max(0) as u32, h.max(0) as u32);
            }
        }
    }
    let Ok(map) = buffer.map_readable() else { return };
    let pts = buffer.pts().or(buffer.dts()).map(|t| t.useconds()).unwrap_or(0);
    let key = kind == AUDIO || !buffer.flags().contains(gst::BufferFlags::DELTA_UNIT);
    hub.push(Frame::new(kind, key, pts, wall_us(), map.as_slice()));
}
