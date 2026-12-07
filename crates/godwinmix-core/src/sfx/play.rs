//! One play: `sfx-{id}` (an `appsrc`) on a request pad of the programme's
//! `amix` or a bus's mixer.
//!
//! The buffers are stamped from the programme's running time when the pad
//! is fired and pushed all at once; the appsrc's own thread feeds them to
//! the mixer at their time. The mixer loop takes the play out once the
//! clip's length and the mixer's latency have passed: the EOS leaves the
//! appsrc while the mixer still holds up to a second of it, so it is not
//! the signal. Nothing here blocks a streaming thread.
//!
//! The appsrc says it can wait as long as asked (`max-latency` none). With
//! its default it answered under a second, under the programme mixer's
//! one second floor, and the mixer warned that it could not set its latency
//! on every cycle the play was in it.

use super::clip::Clip;
use anyhow::{anyhow, Context, Result};
use godwinmix_protocol::sfx::SfxPlaying;
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;

/// The elements of one play.
pub struct Play {
    pub info: SfxPlaying,
    src: gst_app::AppSrc,
    mixer: gst::Element,
    pad: gst::Pad,
}

/// Where a play goes and what tells the mixer it ended.
pub struct Target<'a> {
    pub pipeline: &'a gst::Pipeline,
    pub mixer: &'a gst::Element,
    /// The programme's running time now.
    pub now: gst::ClockTime,
}

impl Play {
    /// Build the play, link it and push the whole clip.
    pub fn start(info: SfxPlaying, clip: &Clip, volume: f64, to: Target<'_>) -> Result<Play> {
        let src = gst_app::AppSrc::builder()
            .name(format!("sfx-{}", info.id))
            .caps(&clip.caps)
            .format(gst::Format::Time)
            .is_live(true)
            .max_bytes(0)
            .build();
        src.set_latency(gst::ClockTime::ZERO, gst::ClockTime::NONE);
        let pad = to.mixer.request_pad_simple("sink_%u").ok_or_else(|| anyhow!("the audio mixer gave no pad"))?;
        pad.set_property("volume", volume);
        let play = Play { info, src, mixer: to.mixer.clone(), pad };
        if let Err(e) = play.wire(clip, to) {
            play.stop();
            return Err(e);
        }
        Ok(play)
    }

    fn wire(&self, clip: &Clip, to: Target<'_>) -> Result<()> {
        to.pipeline.add(&self.src).context("adding the pad's source")?;
        let out = self.src.static_pad("src").ok_or_else(|| anyhow!("appsrc has no src pad"))?;
        out.link(&self.pad).context("linking the pad's source to the mixer")?;
        self.src.sync_state_with_parent().context("starting the pad's source")?;
        for b in &clip.buffers {
            let mut b = b.copy();
            let pts = b.pts().unwrap_or(gst::ClockTime::ZERO);
            b.make_mut().set_pts(to.now + pts);
            let _ = self.src.push_buffer(b);
        }
        let _ = self.src.end_of_stream();
        Ok(())
    }

    /// Take the play out. The mixer pad goes first: releasing it flushes the
    /// appsrc thread out of the mixer's chain function before it is joined.
    pub fn stop(&self) {
        self.mixer.release_request_pad(&self.pad);
        self.src.set_locked_state(true);
        let _ = self.src.set_state(gst::State::Null);
        if let Some(parent) = self.src.parent().and_then(|p| p.downcast::<gst::Bin>().ok()) {
            let _ = parent.remove(&self.src);
        }
    }
}
