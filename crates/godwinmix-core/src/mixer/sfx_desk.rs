//! The mixer's half of `crate::sfx`: the plays that are in the pipeline now.
//!
//! A play is built when a pad is fired and taken out when it ends or is
//! stopped, so with nothing playing there is nothing here.

use super::{Command, Mixer, MIN_UPSTREAM_LATENCY_NS};
use crate::buses::Refusal;
use crate::sfx::play::{Play, Target};
use crate::sfx::{SfxAnswer, SfxCall};
use godwinmix_protocol::sfx::SfxPlaying;
use std::collections::HashMap;
use tokio::sync::oneshot;

/// Past the end of a play and the mixer's latency, before it is taken out.
const END_MARGIN: std::time::Duration = std::time::Duration::from_millis(500);

/// The answer to an `sfx.*` call, or why nothing moved.
pub type SfxReply = oneshot::Sender<Result<SfxAnswer, String>>;

/// The plays, and a count per pad for their ids.
#[derive(Default)]
pub struct SfxDesk {
    plays: Vec<Play>,
    counts: HashMap<String, u64>,
}

impl SfxDesk {
    fn playing(&self) -> Vec<SfxPlaying> {
        self.plays.iter().map(|p| p.info.clone()).collect()
    }

    fn next_id(&mut self, pad: &str) -> String {
        let n = self.counts.entry(pad.to_string()).or_insert(0);
        *n += 1;
        format!("{pad}-{n}")
    }

    /// Take out the plays `keep` says no to, and name them.
    fn take_out(&mut self, keep: impl Fn(&SfxPlaying) -> bool) -> Vec<String> {
        let (gone, kept): (Vec<Play>, Vec<Play>) = std::mem::take(&mut self.plays).into_iter().partition(|p| !keep(&p.info));
        self.plays = kept;
        gone.iter().for_each(Play::stop);
        gone.into_iter().map(|p| p.info.id).collect()
    }

    /// Stop everything, for a mixer shutting down.
    pub fn shutdown(&mut self) {
        self.take_out(|_| false);
    }
}

impl Mixer {
    /// One `sfx.*` call off the queue.
    pub(super) fn sfx_call(&mut self, call: SfxCall, reply: Option<SfxReply>) {
        let outcome = match call {
            SfxCall::Play { pad, bus, clip, volume } => self.sfx_play(pad, bus, &clip, volume),
            SfxCall::Stop { name, id } => Ok(self.sfx_stop(name, id)),
            SfxCall::List => Ok(SfxAnswer::default()),
            SfxCall::Ended(id) => {
                self.sfx.take_out(|p| p.id != id);
                Ok(SfxAnswer::default())
            }
        };
        let caps = Some(self.canvas.audio());
        let outcome = outcome.map(|a| SfxAnswer { playing: self.sfx.playing(), caps, ..a });
        if let Some(reply) = reply {
            let _ = reply.send(outcome);
        }
    }

    fn sfx_play(&mut self, pad: String, bus: Option<String>, clip: &crate::sfx::clip::Clip, volume: f64) -> Result<SfxAnswer, String> {
        let mixer = match &bus {
            None => self.amix.clone(),
            Some(b) => self.desk.bus_mixer(b).map_err(|r: Refusal| format!("{r}. audio.bus.list shows the buses; leave bus out to play into the programme"))?,
        };
        let now = self.running_time().ok_or("the programme is not running yet, so there is no time to play the pad at")?;
        let id = self.sfx.next_id(&pad);
        let info = SfxPlaying { id: id.clone(), pad, bus, duration_ms: clip.duration.mseconds() };
        let to = Target { pipeline: &self.program, mixer: &mixer, now };
        let play = Play::start(info.clone(), clip, volume, to).map_err(|e| format!("{e:#}"))?;
        self.sfx.plays.push(play);
        // Out once it has been heard: its length, the mixer's latency, and a
        // little over. A stop before then takes it out at once.
        let handle = self.handle.clone();
        let after = std::time::Duration::from_nanos(clip.duration.nseconds() + MIN_UPSTREAM_LATENCY_NS as u64) + END_MARGIN;
        self.rt.spawn(async move {
            tokio::time::sleep(after).await;
            let _ = handle.send(Command::Sfx(SfxCall::Ended(id), None));
        });
        Ok(SfxAnswer { started: Some(info), ..Default::default() })
    }

    fn sfx_stop(&mut self, name: Option<String>, id: Option<String>) -> SfxAnswer {
        let stopped = self.sfx.take_out(|p| {
            let by_id = id.as_deref().is_some_and(|i| i == p.id);
            let by_name = name.as_deref().is_some_and(|n| n == p.pad);
            let all = id.is_none() && name.is_none();
            !(by_id || by_name || all)
        });
        SfxAnswer { stopped, ..Default::default() }
    }
}
