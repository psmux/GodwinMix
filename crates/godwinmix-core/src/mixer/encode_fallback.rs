//! The programme's video encoder, built again after it failed.
//!
//! `encoder::guard` keeps a failing encoder from stopping the raw programme.
//! This is the other half: getting encoded video flowing again. Once the
//! failed chain is down, its elements are taken out of the pipeline and a new
//! chain is built in their place, joined to the same encoded tee, on the next
//! encoder the catalogue offers on this machine for the same codec. A software
//! one comes first, since a hardware encoder that failed on a busy frame will
//! fail on the next one; then anything else installed. With nothing else to
//! offer it is the same encoder again, fresh, which is what a passing fault
//! needs. `Encoder` stops trying if that keeps failing.

use super::{encode_bridge, parser_for, Event, Mixer, Severity};
use crate::catalogue::apply::Vars;
use crate::catalogue::select::{Chosen, GraphicsChoice, GstRegistry};
use crate::config::{Accel, Config};
use crate::gstutil::make;
use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;
use tracing::{error, warn};

/// What the video encode chain was built from, and which encoders have
/// failed here since boot.
pub(super) struct Ladder {
    gfx: GraphicsChoice,
    vars: Vars,
    offset_ns: i64,
    current: Chosen,
    failed: Vec<String>,
}

impl Ladder {
    pub(super) fn new(gfx: GraphicsChoice, vars: Vars, offset_ns: i64, current: Chosen) -> Self {
        Self { gfx, vars, offset_ns, current, failed: Vec::new() }
    }

    /// The encoder to build now that the current one has failed.
    fn next(&mut self, cfg: &Config) -> Chosen {
        if !self.failed.contains(&self.current.id) {
            self.failed.push(self.current.id.clone());
        }
        pick(cfg, &self.current.codec, &self.failed).unwrap_or_else(|| self.current.clone())
    }
}

/// The best installed encoder for `codec` that has not failed here, a software
/// one first.
fn pick(cfg: &Config, codec: &str, failed: &[String]) -> Option<Chosen> {
    let cat = crate::catalogue::init(Some(cfg), None).ok()?;
    let mut cat = (*cat).clone();
    for e in cat.video.iter_mut() {
        if e.codec != codec || failed.contains(&e.id()) {
            e.disabled = true;
        }
    }
    let mut req = crate::catalogue::request_from(cfg, &cat);
    [Accel::Software, Accel::Auto].into_iter().find_map(|pin| {
        req.encode = pin;
        cat.pick_video_encoder(&req, &GstRegistry).ok()
    })
}

/// The chain `Mixer::build` makes, on `chosen`, added to the programme with
/// its states locked and joined to the encoded tee. `Encoder` brings it up.
fn build(program: &gst::Pipeline, l: &Ladder, chosen: &Chosen, tee: &gst::Element) -> Result<Vec<gst::Element>> {
    let mut chain = vec![crate::gstutil::queue_thread("venc-q")?];
    chain.extend(encode_bridge(&l.gfx, chosen)?);
    let venc = make(&chosen.element, "venc")?;
    crate::catalogue::apply::apply(&venc, &chosen.properties, &l.vars);
    crate::catalogue::apply::apply_keyframe(&venc, chosen.keyframe.as_ref(), &l.vars);
    chain.push(venc.clone());
    chain.extend(parser_for(chosen.parser.as_deref(), "vparse")?);
    for el in &chain {
        el.set_locked_state(true);
    }
    program.add_many(&chain).context("adding the rebuilt video encode chain")?;
    chain.push(tee.clone());
    if let Err(e) = gst::Element::link_many(&chain) {
        let _ = program.remove_many(&chain[..chain.len() - 1]);
        return Err(anyhow::Error::from(e).context("linking the rebuilt video encode chain"));
    }
    if let Some(sink) = venc.static_pad("sink") {
        sink.set_offset(l.offset_ns);
    }
    Ok(chain)
}

impl Mixer {
    /// A demand for the programme encoder off the queue, and the rebuild a
    /// failed one may be waiting on.
    pub(super) fn encoder_demand(&mut self, d: crate::encoder::EncoderDemand) -> Result<()> {
        self.encoder.demand(d)?;
        if self.encoder.rebuild_due() {
            self.rebuild_video_encoder()?;
        }
        Ok(())
    }

    fn rebuild_video_encoder(&mut self) -> Result<()> {
        let old = self.encoder.video_elements();
        let Some((tee, dead)) = old.split_last() else { return Ok(()) };
        let was = self.encode_ladder.current.element.clone();
        // At NULL already: the stop that took the chain down put them there.
        for el in dead {
            let _ = el.set_state(gst::State::Null);
            let _ = self.program.remove(el);
        }
        loop {
            let chosen = self.encode_ladder.next(&self.cfg);
            let retry = self.encode_ladder.failed.contains(&chosen.id);
            match build(&self.program, &self.encode_ladder, &chosen, tee) {
                Ok(chain) => {
                    let now = chosen.element.clone();
                    let message = if retry {
                        warn!(encoder = %now, "programme video encoder failed and nothing else here encodes this codec; starting it again");
                        format!("The programme video encoder {now} failed. Programme, preview and multiview carried on; the encoder was started again.")
                    } else {
                        warn!(from = %was, to = %now, "programme video encoder failed; encoding on the next one the catalogue offers");
                        self.enc.note_fallback(Some(format!("{now}, after {was} failed")));
                        format!("The programme video encoder {was} failed. Programme, preview and multiview carried on; encoding moved to {now}.")
                    };
                    let _ = self.events.send(Event::Alert { severity: Severity::Warning, message, action: None });
                    self.encode_ladder.current = chosen;
                    return self.encoder.replace_video(chain);
                }
                Err(e) if !retry => {
                    warn!(?e, encoder = %chosen.element, "could not build this encoder after a failure; trying the next");
                    self.encode_ladder.current = chosen;
                }
                Err(e) => {
                    error!(?e, encoder = %chosen.element, "no programme video encoder could be built after a failure");
                    self.encoder.give_up(&format!("no encoder could be built after {was} failed"));
                    let message = format!("The programme video encoder {was} failed and no other could be built. Programme, preview and multiview carry on; outputs get no new video until the core is restarted.");
                    let _ = self.events.send(Event::Alert { severity: Severity::Error, message, action: None });
                    return self.encoder.resume();
                }
            }
        }
    }
}
