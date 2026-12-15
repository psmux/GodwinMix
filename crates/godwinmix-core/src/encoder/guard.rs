//! What keeps an encode chain's failure out of the raw programme.
//!
//! The encode chain hangs off a raw tee in the programme pipeline. A tee hands
//! each branch's flow return back to whoever pushed into it, so an encoder
//! that answers `GST_FLOW_ERROR` (as `vah264enc` does on some Intel GPUs when a
//! busy frame does not fit the buffer it allocated) answered it to the
//! compositor too: the compositor stopped, went EOS, and took the programme,
//! the preview and the multiview with it. Outputs never had this problem
//! because each runs in a pipeline of its own.
//!
//! The guard sits on the tee pad the chain hangs off. It carries each buffer
//! across itself and reads the answer: a fatal one trips it, is answered to
//! the tee as `OK`, and from then on the branch is fed nothing until the chain
//! is taken down and brought back. Carrying the buffer itself rather than
//! dropping after the fact is what makes it airtight: there is no moment in
//! which the error has happened and the guard does not yet know.

use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tracing::error;

pub type OnTrip = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
pub struct Guard {
    tripped: AtomicBool,
}

impl Guard {
    pub fn tripped(&self) -> bool {
        self.tripped.load(Ordering::Acquire)
    }
}

/// A flow return that means the branch is broken, as against one that means
/// it is going away (flushing, EOS, unlinked), which the tee already handles.
fn fatal(e: gst::FlowError) -> bool {
    !matches!(e, gst::FlowError::Flushing | gst::FlowError::Eos | gst::FlowError::NotLinked)
}

/// Guard `pad`, a raw tee's pad that the `tag` encode chain hangs off.
pub fn install(pad: &gst::Pad, tag: &'static str, on_trip: Option<OnTrip>) -> Arc<Guard> {
    let guard = Arc::new(Guard::default());
    let g = guard.clone();
    pad.add_probe(gst::PadProbeType::BUFFER | gst::PadProbeType::BUFFER_LIST, move |pad, info| {
        if g.tripped() {
            info.data = None;
            info.flow_res = Ok(gst::FlowSuccess::Ok);
            return gst::PadProbeReturn::Handled;
        }
        let Some(peer) = pad.peer() else { return gst::PadProbeReturn::Ok };
        let res = match info.data.take() {
            Some(gst::PadProbeData::Buffer(b)) => peer.chain(b),
            Some(gst::PadProbeData::BufferList(l)) => peer.chain_list(l),
            other => {
                info.data = other;
                return gst::PadProbeReturn::Ok;
            }
        };
        info.flow_res = match res {
            Err(e) if fatal(e) => {
                if !g.tripped.swap(true, Ordering::AcqRel) {
                    error!(
                        chain = tag,
                        flow = ?e,
                        "the programme {tag} encoder failed; the raw programme carries on without it while the encoder is rebuilt"
                    );
                    if let Some(f) = &on_trip {
                        f();
                    }
                }
                Ok(gst::FlowSuccess::Ok)
            }
            other => other,
        };
        gst::PadProbeReturn::Handled
    });
    guard
}
