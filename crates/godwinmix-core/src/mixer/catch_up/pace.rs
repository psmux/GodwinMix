//! A clip runs a short way ahead of the clock, never as far as its queues let
//! it.
//!
//! A file is not live: its decoder makes frames as fast as the programme's
//! queues take them. With nothing else holding it back, a clip kept its tee
//! five seconds ahead of the programme's clock, the sum of every queue below
//! it and the compositor's second of latency. That is harmless to the
//! programme, which draws each frame when it is due, but not to a branch that
//! joins the tee later: a mosaic tile, or the Studio preview drawn off it. Such
//! a branch only ever sees the frames the decoder makes from then on, which
//! are all five seconds ahead, while the frames between now and then are
//! already in the programme's queues. So a tile or a preview built while a
//! clip played had nothing to draw for as long as the clip ran ahead: on
//! 2026-12-15 the Studio preview stood on one frame for two seconds and jumped
//! four whenever it was rebuilt after a take.
//!
//! Until 0.3.38 every new tile stalled the clip's decoder for that long (see
//! `gstutil::hold_reconfigure`), which drained the lead as a side effect and
//! hid this. Now each frame is held at the entry of the clip's tee until it is
//! due within [`AHEAD`] on the programme's timeline, as a sink that syncs to
//! the clock would hold it, so whatever joins the tee gets a frame within
//! that much. The programme loses none of its headroom against a slow decode:
//! its compositor waits out a second of latency past that.

use crate::mixer::TimelineAligner;
use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::Arc;

/// How far ahead of its time a clip's frame enters its tee: a quarter of a
/// second, so a tile or preview built while it plays waits at most that long
/// for its first frame, and stays smooth after it.
pub(in crate::mixer) const AHEAD: i64 = 250_000_000;

/// The longest one wait lasts before the pad is looked at again, so a seek's
/// flush or a source being stopped is never held up for longer than this.
const SLICE: u64 = 40_000_000;

/// A frame due further ahead than this is let through at once. A file has no
/// reason to be that far ahead of the timeline the aligner put it on, so the
/// timeline is not this frame's, and holding the source for it would freeze
/// it.
const MOST: i64 = 10_000_000_000;

impl TimelineAligner {
    /// Hold each frame entering `pad`, the sink pad of this clip's video tee,
    /// until it is due within [`AHEAD`]. Does nothing for a live source,
    /// whose frames come at their own pace.
    pub(in crate::mixer) fn pace(self: &Arc<Self>, pad: &gst::Pad) {
        if !self.clip {
            return;
        }
        let me = Arc::downgrade(self);
        pad.add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
            let Some(me) = me.upgrade() else { return gst::PadProbeReturn::Remove };
            if let Some(pts) = info.buffer().and_then(|b| b.pts()) {
                me.hold(pad, pts);
            }
            gst::PadProbeReturn::Ok
        });
    }

    /// Wait on the programme's clock until a frame at `pts` is due within
    /// [`AHEAD`]: the same arithmetic as `lead_of`, read again after every
    /// slice, so a seek or a restart that clears the offset, or a catch up
    /// that moves it, takes effect at once.
    fn hold(&self, pad: &gst::Pad, pts: gst::ClockTime) {
        let Some(clock) = self.clock.as_ref() else { return };
        let base = self.base.unwrap_or(gst::ClockTime::ZERO).nseconds() as i64;
        let Some(running) = pad
            .sticky_event::<gst::event::Segment>(0)
            .and_then(|e| e.segment().downcast_ref::<gst::ClockTime>().and_then(|s| s.to_running_time(pts)))
        else {
            return;
        };
        loop {
            if pad.pad_flags().contains(gst::PadFlags::FLUSHING) {
                return;
            }
            let Some(offset) = *self.offset.lock() else { return };
            let now = clock.time().nseconds() as i64 - base;
            let wait = running.nseconds() as i64 + offset - self.catch.total() - AHEAD - now;
            if wait <= 0 || wait > MOST {
                return;
            }
            let until = clock.time() + gst::ClockTime::from_nseconds((wait as u64).min(SLICE));
            let _ = clock.new_single_shot_id(until).wait();
        }
    }
}
