//! The guard's side of the timeline aligner: measuring each frame's lead as it
//! enters the programme pipeline, and acting on the supervisor's tick.

use super::{Verdict, Window};
use crate::mixer::TimelineAligner;
use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Instant;
use tracing::{debug, info, warn};

/// How far ahead of now a clip's late first frame is put, so the queue and
/// the compositor's own wait do not make it late again. Under a frame.
const ON_ARRIVAL_ROOM: i64 = 20_000_000;

impl TimelineAligner {
    /// Measure every buffer entering `queue`, the source's programme queue,
    /// into `pick`'s window. Two loads, a clock read and an atomic minimum.
    pub(in crate::mixer) fn watch_lead(
        self: &Arc<Self>,
        queue: &gst::Element,
        pick: fn(&TimelineAligner) -> &Window,
        branch: usize,
    ) {
        let Some(pad) = queue.static_pad("sink") else { return };
        let me: Weak<Self> = Arc::downgrade(self);
        pad.add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
            let Some(me) = me.upgrade() else { return gst::PadProbeReturn::Remove };
            if let Some(lead) = info.buffer().and_then(|b| me.lead_of(pad, b)) {
                pick(&me).note(me.on_arrival(branch, lead));
            }
            gst::PadProbeReturn::Ok
        });
    }

    /// A clip's first buffer on a branch since its offset was decided, if it
    /// arrived after its time, moves the whole source later so it is due
    /// [`ON_ARRIVAL_ROOM`] from now. See `TimelineAligner`. Answers the lead
    /// the buffer has once that is done.
    ///
    /// On the streaming thread that brings the buffer, before the queue
    /// takes it: the queue's src pad sends its segment again, shifted, ahead
    /// of this buffer, so the move holds from this frame on.
    fn on_arrival(&self, branch: usize, lead: i64) -> i64 {
        // Under a millisecond late is on time for any compositor.
        if !self.clip || !self.first[branch].swap(false, Ordering::Relaxed) || lead > -1_000_000 {
            return lead;
        }
        let by = lead - ON_ARRIVAL_ROOM;
        let total = self.catch.apply(by);
        if let Some(offset) = *self.offset.lock() {
            self.tiles.set_offset(offset - total);
        }
        info!(
            source = %self.id,
            branch = if branch == 0 { "video" } else { "audio" },
            late_ms = -lead / 1_000_000,
            "a clip's first frame came after its time; placed it later by that much"
        );
        ON_ARRIVAL_ROOM
    }

    /// How long `buffer` will wait on the programme's timeline before it is
    /// due, in nanoseconds. Negative when it arrived after its time.
    fn lead_of(&self, pad: &gst::Pad, buffer: &gst::BufferRef) -> Option<i64> {
        let offset = (*self.offset.lock())?;
        let now = self.clock.as_ref()?.time().checked_sub(self.base.unwrap_or(gst::ClockTime::ZERO))?;
        let event = pad.sticky_event::<gst::event::Segment>(0)?;
        let segment = event.segment().downcast_ref::<gst::ClockTime>()?;
        let running = segment.to_running_time(buffer.pts()?)?;
        Some(running.nseconds() as i64 + offset - self.catch.total() - now.nseconds() as i64)
    }

    /// One supervisor tick of the guard. A source that can be scrubbed is a
    /// file, which runs ahead of the clock by design, and is left alone.
    pub(in crate::mixer) fn keep_up(&self, seekable: bool, now: Instant) {
        if seekable {
            return;
        }
        let (verdict, least) = self.catch.review(now);
        debug!(source = %self.id, lead_ms = ?least.map(|l| l / 1_000_000), "least lead this tick");
        match verdict {
            Verdict::Hold => {}
            Verdict::CatchUp(by) => {
                let total = self.catch.apply(by);
                if let Some(offset) = *self.offset.lock() {
                    self.tiles.set_offset(offset - total);
                }
                info!(
                    source = %self.id,
                    behind_ms = least.unwrap_or(0) / 1_000_000,
                    caught_up_ms = by / 1_000_000,
                    total_ms = total / 1_000_000,
                    "a live source was running behind its own frames; dropped to the newest"
                );
            }
            Verdict::GiveUp => warn!(
                source = %self.id,
                behind_ms = least.unwrap_or(0) / 1_000_000,
                "this source filled its queues again straight after a catch up, so it is not \
                 live; it is left as it is until it restarts"
            ),
        }
    }
}
