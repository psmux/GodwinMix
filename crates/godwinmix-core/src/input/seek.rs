//! A clip's seek, which a clip with no sound must not refuse.
//!
//! A pipeline sends a seek to every sink it holds and answers yes only if all
//! of them took it. A clip with no audio track still has the audio half of the
//! normaliser and its proxy, with nothing upstream of them to take a seek, so
//! that sink said no while the picture's sink had moved the clip. The mixer
//! read the no as a failure and rebuilt the source, on every loop of a clip set
//! to `repeat`. On 0.3.25 a video only clip without faststart went round that
//! way, and so does one with it: the container was never the cause.
//!
//! The rebuild cost more than the seek. The new pipeline's timeline starts
//! again from the beginning, so the slot queue on the programme side read its
//! level as 0 ms behind the frames already through it and filled to its byte
//! backstop, 186 MB of 1080p, once a loop (`slot-q-5`, five times an hour).
//!
//! So when the pipeline says no, the same seek is sent through the picture's
//! own sink. The demuxer behind it flushes every stream it has, sound
//! included, so a clip that does have sound loses nothing by it; and the sinks
//! still reset the pipeline's time on the flush, as for any flushing seek.

use anyhow::{bail, Result};
use gstreamer as gst;
use gstreamer::prelude::*;

/// Seek `pipeline` to `position`, falling back to its picture's sink `video`
/// when a sink with nothing behind it refuses.
pub(crate) fn clip(pipeline: &gst::Pipeline, video: &gst::Element, flags: gst::SeekFlags, position: gst::ClockTime) -> Result<()> {
    restart_drained_decoders(pipeline);
    if pipeline.seek_simple(flags, position).is_ok() {
        return Ok(());
    }
    let event = gst::event::Seek::new(1.0, flags, gst::SeekType::Set, position, gst::SeekType::None, gst::ClockTime::NONE);
    if video.send_event(event) {
        return Ok(());
    }
    bail!("neither the pipeline nor its picture took the seek")
}

/// Decoders that keep the end of the stream they drained through a flush, so
/// that a seek after the clip has ended loses most of the next pass.
///
/// `openh264dec` drains at EOS by switching its decoder into end of stream
/// mode, and nothing switches it back: its flush (`reset`) does nothing, and
/// only `stop` and `start` make a new decoder. Fed a stream with B-frames
/// after that, it hands out two or three pictures and then drops every frame
/// as one it cannot find. A clip set to repeat seeks back to the start after
/// its EOS, so every other pass stood on its third frame for the whole pass
/// (the pass after it drained early, with almost nothing decoded, and played).
/// Measured on GStreamer 1.28 with a 1080p30 x264 file, frames out of the
/// decoder per pass: 120, 2, 120, 2, 120 with `openh264dec`, 120 every pass
/// with `avdec_h264`.
const KEEPS_DRAINED_STATE: &[&str] = &["openh264dec"];

/// Give every decoder of [`KEEPS_DRAINED_STATE`] that has drained and not
/// been flushed since a new decoder, the way a stop and start does: down to
/// READY and back. Answers how many were restarted.
///
/// Only one that has drained. Its src pad still holds the EOS it sent (a
/// flush stop takes that off), and its streaming thread is idle with nothing
/// left to push, so the state change waits on nothing. A decoder in mid
/// stream is left alone: a scrub never drained it, and its flush is enough.
pub(crate) fn restart_drained_decoders(pipeline: &gst::Pipeline) -> usize {
    let mut restarted = 0;
    for element in pipeline.iterate_recurse().into_iter().flatten() {
        let Some(factory) = element.factory() else { continue };
        if !KEEPS_DRAINED_STATE.contains(&factory.name().as_str()) {
            continue;
        }
        let drained = element
            .static_pad("src")
            .is_some_and(|pad| pad.sticky_event::<gst::event::Eos>(0).is_some());
        if !drained {
            continue;
        }
        if element.set_state(gst::State::Ready).is_err() || element.sync_state_with_parent().is_err() {
            tracing::warn!(element = %element.name(), "could not restart a drained decoder before a seek");
            continue;
        }
        tracing::debug!(element = %element.name(), "restarted a drained decoder before a seek");
        restarted += 1;
    }
    restarted
}

#[cfg(test)]
#[path = "seek_tests.rs"]
mod tests;
