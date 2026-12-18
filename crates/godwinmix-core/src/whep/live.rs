//! WebRTC and fast mode viewers for a stream that arrives already encoded,
//! one frame at a time: a channel's watch link, whose frames the HLS
//! packager reads off the relay. Nothing is encoded again for the picture;
//! the sound is made Opus once for every viewer.
//!
//! ```text
//!   appsrc (H.264 or H.265) ──► parser ──► Annex B ──► tee ──► WebRTC viewers
//!                                                        └──► fast mode hub
//!   appsrc (AAC) ──► decodebin ──► opusenc ──► tee ──► WebRTC viewers, hub
//! ```
//!
//! Built when the first viewer asks and dropped by its owner once nobody
//! has watched for a while, so a link nobody plays this way costs nothing.
//! Frames are stamped as they arrive, which is when a live viewer wants
//! them; the keyframe a new WebRTC viewer needs is the source's next one.

use super::fast::tap::taps;
use super::params::{video_send, WhepParams};
use super::server::Server;
use super::tees::{annex_b, opus_branch, tee};
use crate::gstutil::make;
use anyhow::{anyhow, Context, Result};
use godwinmix_protocol::rendition::VideoCodec;
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Live {
    pipeline: gst::Pipeline,
    video: gst_app::AppSrc,
    audio: Option<gst_app::AppSrc>,
    pub server: Arc<Server>,
    pub caps: (gst::Caps, Option<gst::Caps>),
    last_watched: parking_lot::Mutex<Instant>,
}

fn appsrc(name: &str, caps: &gst::Caps) -> Result<gst_app::AppSrc> {
    let src = make("appsrc", name)?.downcast::<gst_app::AppSrc>().map_err(|_| anyhow!("appsrc is not an AppSrc"))?;
    src.set_caps(Some(caps));
    src.set_is_live(true);
    src.set_do_timestamp(true);
    src.set_format(gst::Format::Time);
    src.set_property("max-bytes", 8u64 << 20);
    src.set_property_from_str("leaky-type", "downstream");
    Ok(src)
}

impl Live {
    /// Build and start one. `video` is the stream's caps as its header gave
    /// them (`avc` with `codec_data`, or `hvc1`), `audio` AAC's, if any.
    pub fn start(id: &str, video: &gst::Caps, audio: Option<&gst::Caps>, params: WhepParams, key: String) -> Result<Live> {
        let codec = match video.structure(0).map(|s| s.name().as_str()) {
            Some("video/x-h264") => VideoCodec::H264,
            Some("video/x-h265") => VideoCodec::H265,
            other => return Err(anyhow!("WebRTC here carries H.264 or H.265 from a channel, not {}", other.unwrap_or("nothing"))),
        };
        let send = video_send(codec).context("no payloader for the channel's picture")?;
        let pipeline = gst::Pipeline::with_name(&format!("live-{id}"));
        let vsrc = appsrc(&format!("live-{id}-vsrc"), video)?;
        let parse = make(send.parser.unwrap_or("identity"), &format!("live-{id}-vparse"))?;
        crate::probe::set_int(&parse, "config-interval", -1);
        let bs = annex_b(send.encoding, &format!("live-{id}-vbs"))?.context("no byte stream filter")?;
        let vtee = tee(&format!("live-{id}-vtee"))?;
        pipeline.add_many([vsrc.upcast_ref(), &parse, &bs, &vtee]).context("adding the live video chain")?;
        gst::Element::link_many([vsrc.upcast_ref(), &parse, &bs, &vtee]).context("linking the live video chain")?;
        let (asrc, atee) = match audio {
            Some(c) => {
                let src = appsrc(&format!("live-{id}-asrc"), c)?;
                pipeline.add(&src).context("adding the live audio source")?;
                let atee = opus_branch(&pipeline, src.upcast_ref(), &format!("live-{id}"))?;
                (Some(src), Some(atee))
            }
            None => (None, None),
        };
        let server = Server::new(id, params, key);
        server.attach(&pipeline, &vtee, atee.as_ref(), send);
        taps(&pipeline, send.encoding, &vtee, atee.as_ref(), &server.hub, &format!("live-{id}-fast"))?;
        pipeline.set_state(gst::State::Playing).context("starting the live pipeline")?;
        let caps = (video.clone(), audio.cloned());
        Ok(Live { pipeline, video: vsrc, audio: asrc, server, caps, last_watched: parking_lot::Mutex::new(Instant::now()) })
    }

    /// One video frame, as it came: length prefixed NAL units for `avc`.
    pub fn video(&self, frame: &[u8], key: bool) {
        let mut b = gst::Buffer::from_slice(frame.to_vec());
        if !key {
            b.get_mut().expect("a new buffer is writable").set_flags(gst::BufferFlags::DELTA_UNIT);
        }
        let _ = self.video.push_buffer(b);
    }

    /// One AAC frame.
    pub fn audio(&self, frame: &[u8]) {
        if let Some(a) = &self.audio {
            let _ = a.push_buffer(gst::Buffer::from_slice(frame.to_vec()));
        }
    }

    pub fn viewers(&self) -> usize {
        self.server.viewers() + self.server.hub.viewers()
    }

    /// How long since anybody watched. Its owner drops it past a limit.
    pub fn idle(&self) -> Duration {
        let mut last = self.last_watched.lock();
        if self.viewers() > 0 {
            *last = Instant::now();
        }
        last.elapsed()
    }

    /// What the pipeline said went wrong, if it did.
    pub fn failure(&self) -> Option<String> {
        let bus = self.pipeline.bus()?;
        while let Some(m) = bus.pop_filtered(&[gst::MessageType::Error]) {
            if let gst::MessageView::Error(e) = m.view() {
                return Some(e.error().to_string());
            }
        }
        None
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.server.detach();
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}
