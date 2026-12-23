//! `flvdemux` past the end of FLV's 32 bit clock.
//!
//! An FLV tag's time is 32 bits of milliseconds, so it comes round to zero
//! after 49.7 days. `flvdemux` hands that on as it is: every buffer after it
//! is 49.7 days before the one it follows, and what comes after the demuxer
//! drops them all. [`carry_on`] puts the days back as the buffers leave.
//!
//! The network plugins have the same file in `plugins/netkit`: the core and a
//! plugin share no media crate.

use std::sync::Mutex;

use gstreamer as gst;
use gstreamer::prelude::*;

/// Once round the clock, in nanoseconds.
const ROUND: i64 = (1 << 32) * 1_000_000;

/// Keep the times of every pad of `demux`, an `flvdemux`, going forward.
/// Call it before anything else listens for the element's pads.
pub fn carry_on(demux: &gst::Element) {
    demux.connect_pad_added(|_, pad| {
        if pad.direction() != gst::PadDirection::Src {
            return;
        }
        let last = Mutex::new(None);
        pad.add_probe(gst::PadProbeType::BUFFER | gst::PadProbeType::EVENT_DOWNSTREAM, move |_, info| {
            let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
            match &mut info.data {
                Some(gst::PadProbeData::Buffer(b)) => buffer(b, &mut last),
                Some(gst::PadProbeData::Event(e)) => gap(e, &last),
                _ => {}
            }
            gst::PadProbeReturn::Ok
        });
    });
}

fn buffer(b: &mut gst::Buffer, last: &mut Option<i64>) {
    let (pts, dts) = (b.pts(), b.dts());
    let Some(at) = dts.or(pts) else { return };
    let near = last.unwrap_or(at.nseconds() as i64);
    let (new_pts, new_dts) = (pts.map(|t| nearest(t, near)), dts.map(|t| nearest(t, near)));
    *last = new_dts.or(new_pts).map(|t| t.nseconds() as i64);
    if (new_pts, new_dts) != (pts, dts) {
        let b = b.make_mut();
        b.set_pts(new_pts);
        b.set_dts(new_dts);
    }
}

/// The demuxer says a quiet stream has nothing up to a time, on the same clock.
fn gap(e: &mut gst::Event, last: &Option<i64>) {
    let gst::EventView::Gap(g) = e.view() else { return };
    let ((at, length), Some(near)) = (g.get(), *last) else { return };
    let moved = nearest(at, near);
    if moved != at {
        *e = gst::event::Gap::builder(moved).duration(length).seqnum(e.seqnum()).build();
    }
}

/// `t` moved by whole rounds of the clock to be the nearest it can to `near`.
fn nearest(t: gst::ClockTime, near: i64) -> gst::ClockTime {
    let t = t.nseconds() as i64;
    let rounds = (near - t + ROUND / 2).div_euclid(ROUND);
    gst::ClockTime::from_nseconds((t + rounds * ROUND).max(0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_taken_for_the_nearest_one_it_can_be() {
        let ms = |t: u64| gst::ClockTime::from_mseconds(t);
        let at = |t: u64| ms(t).nseconds() as i64;
        let round = 1u64 << 32;
        assert_eq!(nearest(ms(40), at(0)), ms(40));
        assert_eq!(nearest(ms(20), at(round - 20)), ms(round + 20));
        assert_eq!(nearest(ms(round - 10), at(round + 20)), ms(round - 10), "sound from just before");
        assert_eq!(nearest(ms(round - 10), at(5 * round + 20)), ms(5 * round - 10));
        assert_eq!(nearest(ms(500), at(3 * round)), ms(3 * round + 500));
    }
}
