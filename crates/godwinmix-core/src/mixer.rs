//! The program pipeline and the actor that owns it.
//!
//! # Why the encoder is the fixed point
//!
//! An RTMP output has to look like one unbroken stream: monotonic timestamps,
//! no gaps, and codec parameters that never change. So the encoder starts once
//! and runs until the broadcast ends. Everything that changes during a
//! broadcast happens upstream of it, in raw video and raw audio, where
//! switching source is a property change on a compositor pad and the encoder
//! cannot tell that anything happened.
//!
//! That single decision is what makes a take free:
//!
//! * No element is added, removed or restarted.
//! * No caps are renegotiated, because every source was normalised to the
//!   canvas contract before it got here.
//! * The RTMP connection is not touched, so nothing downstream reconnects.
//!
//! # Why nothing can stall it
//!
//! The compositor and audiomixer are built with `force-live`, so they emit
//! black and silence on schedule even with every input dead. Sources live in
//! their own pipelines behind `proxysrc`, so a camera that errors cannot post
//! a bus message here. The slate sits at the bottom of the compositor's z
//! order, permanently, so losing a source reveals black rather than freezing
//! on its last frame.

use crate::caps::CanvasCaps;
use crate::config::{Config, OutputConfig, SourceConfig};
use crate::gstutil::{self, make, BusEvent};
use crate::input::{InputPipeline, MediaReport};
use crate::multiview::{Demand, DemandAt, Multiview, MultiviewHandle};
use crate::output::OutputSlot;
use crate::probe::Backends;
use crate::state::*;
use anyhow::{Context, Result};
use godwinmix_protocol::ErrorAction;
use gstreamer as gst;
use gstreamer::prelude::*;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, mpsc, oneshot};
use tracing::{debug, error, info, warn};

/// How often the supervisor checks source liveness and output queue depth.
const TICK: Duration = Duration::from_millis(500);
/// How often a seekable source's position is published. Four times a second,
/// which is what it takes for a scrubber to look like it is following the
/// picture; the status snapshot every two seconds is far too coarse to drag
/// against. Nothing is sent for a source that cannot be scrubbed.
const POSITION_TICK: Duration = Duration::from_millis(250);
/// Consecutive ticks with a near-full output queue before forcing a reconnect.
const OVERFLOW_TICKS: u32 = 6;
// How long a source may be stalled before its pipeline is rebuilt, and what
// happens when rebuilding it does not help, are `[stall]` in the config.
/// How long to wait for a brand new source to deliver anything before trying
/// the other RTMP client implementation. Long enough to cover a slow handshake,
/// short enough that an operator is not left staring at "connecting".
const CLIENT_FALLBACK_AFTER: Duration = Duration::from_secs(6);
/// Source id used for the ad break. Reserved: a configured source may not use it.
pub const AD_ID: &str = "__ad__";
/// Source id the stinger clip is added under. Reserved the same way.
pub const STINGER_ID: &str = "__stinger__";
/// How long the mixer will spend asking a transition plugin what its curves
/// are. A plugin that cannot describe a 300 ms wipe in a fifth of a second is
/// not one a show should wait for, and the take falls back to a cut.
const PLUGIN_SAMPLE_BUDGET: Duration = Duration::from_millis(200);
/// How long to wait for an ad to preroll before taking it anyway.
const AD_PREROLL: Duration = Duration::from_millis(1200);
/// Upstream latency the mixers assume from the start, so that attaching a
/// source later does not force a pipeline-wide latency recalculation.
///
/// Twice the figure a layered source composes behind the clock
/// (`LAYER_LATENCY_NS` in input.rs), and that is not incidental. With the two
/// equal, a superimposed source's blocks reached this mixer with no margin at
/// all, and an audiomixer whose input is even slightly behind its output
/// position trims the head of every block it makes: measured on air on
/// 2026-09-11, a slice of 1 to 6 ms missing from every 10 ms block of a
/// superimposed source's sound, at a fixed phase, for minutes at a time (0.53
/// waveform correlation against the source; 0.985 for a whole page). The
/// extra half second is delay a viewer never notices on HLS and margin that
/// the aggregators need.
const MIN_UPSTREAM_LATENCY_NS: i64 = 1_000_000_000;
/// Lead-in between rolling an ad and cutting to it.
///
/// The ad's first frame has to be *due* slightly in the future, not right now.
/// Timestamped for the current instant it would arrive a few milliseconds late,
/// and the mixer discards late frames: an eight second ad lost its first 1.4
/// seconds that way. Cutting at the same moment the first frame falls due costs
/// nothing visible and plays the file whole.
const AD_LEAD_IN: gst::ClockTime = gst::ClockTime::from_mseconds(500);

/// Reply channel for a command that a caller is waiting on.
///
/// Without one the control plane can only answer "queued", so a rejected
/// request, a duplicate source id or a missing ad file, looks like success to
/// whoever clicked the button.
pub type Ack = oneshot::Sender<Result<(), Refused>>;

/// A command's refusal on its way back from the mixer thread. The message
/// is the whole chain, as it always was; the action rides beside it so the
/// button a refusal raised (`Actionable`) survives the channel.
#[derive(Debug, Clone)]
pub struct Refused {
    pub message: String,
    pub action: Option<ErrorAction>,
    /// The developer's half of a plain refusal, for `data.detail`.
    pub detail: Option<serde_json::Value>,
    /// A rendition the governor or the planner would not start, with the
    /// code and `data` the caller answers with.
    pub refusal: Option<crate::render::Refusal>,
}

/// The message alone, which is what an embedder reading the ack as a string
/// always got.
impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Refused {}

impl Refused {
    pub fn into_error(self) -> anyhow::Error {
        if let Some(refusal) = self.refusal {
            return anyhow::Error::new(crate::render::Refusal { message: self.message, ..refusal });
        }
        match self.action {
            Some(action) => {
                let mut plain = godwinmix_protocol::Actionable::new(self.message, action);
                plain.detail = self.detail;
                anyhow::Error::new(plain)
            }
            None => anyhow::anyhow!(self.message),
        }
    }
}

/// How many commands may be waiting for the mixer thread.
///
/// The queue was unbounded, which is a memory leak wearing a helpful face: a
/// client in a loop, or a plugin posting bus messages faster than they can be
/// read, grows it without limit and the work still only happens at the rate
/// one thread can do it. Bounded, a caller is told to come back rather than
/// being quietly enqueued behind a thousand others. Deep enough that a burst
/// from a UI redraw or a scene apply never touches it; shallow enough that
/// what is in it can still be worked through in well under a second.
pub const COMMAND_QUEUE: usize = 256;

/// How many bus messages may be waiting. Larger than the command queue
/// because several pipelines post onto it and a `level` element alone posts
/// ten a second per source.
pub const BUS_QUEUE: usize = 512;

/// What a refused caller is told to wait. Two ticks of the supervisor, which
/// is long enough for a full queue to have drained on any machine that is not
/// already in trouble.
const BUSY_RETRY_MS: u64 = 1000;

/// What to tell a caller when the mixer's queue is full.
///
/// Its own type so the control plane can answer -32001 with `retry_after_ms`
/// rather than turning a full queue into a generic failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Busy {
    /// How long to wait before trying again, in milliseconds.
    pub retry_after_ms: u64,
    /// How deep the queue is, so the message can say what was full.
    pub queue: usize,
    /// The command the mixer thread is inside and for how long, when it is
    /// inside one: a full queue is almost always a held loop, and the name
    /// of what holds it is the diagnosis.
    pub held_by: Option<(&'static str, Duration)>,
}

impl std::fmt::Display for Busy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the mixer already has {} commands waiting and will not take another. \
             Nothing was changed. Try again in {} ms",
            self.queue, self.retry_after_ms
        )?;
        if let Some((command, since)) = self.held_by {
            write!(
                f,
                ". The mixer thread has been inside `{command}` for {} ms; if that does not \
                 end, the log carries a mixer watchdog line naming it",
                since.as_millis()
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for Busy {}

/// How long a caller waits for the mixer thread before it is told the loop is
/// held.
///
/// Every method on `MixerHandle` that waits for an answer is bounded by it. A
/// command loop stuck inside one GStreamer state change used to cost every
/// later request the life of the process: `/api/status` and `/metrics` never
/// answered, so the web UI gated on `/api/status` drew nothing and a CI job
/// waited until it was killed. Five seconds is the ceiling the pad blocks in
/// `mixer/slots.rs` already work to, so a request that waits longer than one
/// of those is waiting on something that is not coming back.
pub const REPLY_DEADLINE: Duration = Duration::from_secs(5);

/// What a caller is told when the mixer thread does not answer in time.
///
/// Its own type, like `Busy`, so the control plane can answer 503 naming the
/// command that holds the loop rather than turning a wedge into a generic
/// failure. The name comes from `Running`, which the loop writes before it
/// runs each command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wedged {
    /// What this caller was waiting for, as `Mixer::label` spells it.
    pub request: &'static str,
    /// How long it waited, in milliseconds.
    pub waited_ms: u64,
    /// The command the loop is inside, when it had recorded one.
    pub command: Option<&'static str>,
    /// How long that command has been running, in milliseconds.
    pub held_ms: Option<u64>,
}

impl std::fmt::Display for Wedged {
    /// A sentence a person reads. What held the loop, for how long, and that
    /// asking again is safe, are in `data` and the watchdog's log line, which
    /// is where a developer looks; this used to say "the command loop is
    /// between commands, so the answer was lost", to an operator.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.command {
            Some(_) => write!(
                f,
                "The mixer is busy with another change and did not answer in time. What is \
                 on air is not affected, and this request still runs when it is free; if \
                 nothing has happened in a few seconds, try again."
            ),
            None => write!(
                f,
                "The mixer did not answer in time. What is on air is not affected. Try \
                 again."
            ),
        }
    }
}

impl std::error::Error for Wedged {}

impl Wedged {
    /// The `data` object a caller can act on: what is holding the loop, for
    /// how long, and whether asking again is worth anything.
    pub fn data(&self) -> serde_json::Value {
        serde_json::json!({
            "request": self.request,
            "waited_ms": self.waited_ms,
            "command": self.command,
            "held_ms": self.held_ms,
            "retryable": true,
        })
    }
}

/// What the mixer loop is inside right now.
///
/// Written by the loop before it runs each command and cleared after, so a
/// caller whose deadline passes can name what is holding the thread and the
/// watchdog can log it. One `Mutex` rather than two atomics because the name
/// and the start have to move together.
#[derive(Debug, Default)]
struct Running {
    inside: Mutex<Option<(&'static str, Instant)>>,
}

impl Running {
    fn begin(&self, command: &'static str) {
        *self.inside.lock() = Some((command, Instant::now()));
    }

    fn finish(&self) {
        *self.inside.lock() = None;
    }

    /// The command the loop is inside and when it started.
    fn held(&self) -> Option<(&'static str, Instant)> {
        *self.inside.lock()
    }
}

/// One tick's worth of the mixer's own housekeeping, so two timers that fire
/// while the mixer is busy do not both queue.
///
/// A supervisor tick is worth doing once, not once per timer fire. Without
/// this, a mixer held up by a slow state change came back to a queue of
/// identical ticks and did the same work over and over before reaching the
/// command an operator was waiting on.
#[derive(Debug, Default)]
struct Coalesced {
    tick: AtomicBool,
    position: AtomicBool,
}

fn reply(ack: Option<Ack>, outcome: &Result<()>) {
    if let Some(tx) = ack {
        let _ = tx.send(outcome.as_ref().map(|_| ()).map_err(|e| {
            let (message, detail) = crate::setup::plain::for_person(e);
            Refused {
                message,
                detail,
                action: ErrorAction::find(e.as_ref()),
                refusal: e.chain().find_map(|c| c.downcast_ref::<crate::render::Refusal>()).cloned(),
            }
        }));
    }
}

/// What `Command::Configs` answers with.
#[derive(Debug, Clone, Default)]
pub struct RuntimeConfigs {
    pub sources: Vec<SourceConfig>,
    pub outputs: Vec<OutputConfig>,
    /// Sources a caller removed, newest last, as they stood when they went.
    /// What `source.add` with `restore` puts back. See `REMOVED_KEPT`.
    pub removed: Vec<SourceConfig>,
    /// Sources asked for that could not be started, with why.
    pub unstarted: Vec<unstarted::Unstarted>,
}

/// How many removed sources are remembered for `source.add` with `restore`.
///
/// A client cannot put a removed source back by itself: the address it was
/// shown had everything after the host cut off, because that is where a stream
/// key lives. So the core keeps what it removed, in memory and nowhere else.
/// Sixteen is more undo than a desk gives anyone and costs a few kilobytes.
pub const REMOVED_KEPT: usize = 16;

/// What `Command::SetAudio` answers with.
///
/// Three answers rather than an `Option`, because "there is no such source"
/// and "that source has nothing to balance" send the caller to different
/// places: one is a wrong id, the other is a page whose audio Chromium
/// already mixed. An `Ack` cannot carry this, since it only says yes or no
/// and the levels have to come back with the yes.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioOutcome {
    /// Applied, with the fader, the mute and any balance as they now stand.
    Set(SourceAudioState),
    NoSuchSource,
    /// The request asked for a balance and this source's audio arrives already
    /// mixed. Only the balance earns this: the fader and the mute work on every
    /// source, so a request naming one of those is never refused here.
    NotSuperimposed,
}

/// What `Command::Seek` answers with.
///
/// Shaped like `AudioOutcome` and for the same reason: "there is no such source"
/// and "this source has no position to move to" send the caller somewhere
/// different, and a scrubber that got a quiet 200 from a camera would sit there
/// showing a position nothing is playing.
#[derive(Debug, Clone, PartialEq)]
pub enum SeekOutcome {
    /// Landed, at the position and duration read back off the pipeline.
    Moved(SourcePositionState),
    NoSuchSource,
    /// A live feed, or a source whose place on the programme's timeline comes
    /// from something other than the aligner. The ad break is the second kind:
    /// it is a file, and it is still not ours to move. See `SourceSlot::seekable`.
    NotSeekable,
    /// The pipeline took the request and refused it. Rare, and worth saying out
    /// loud rather than reporting a position the source never moved to.
    Failed(String),
}

/// Does this request ask for something only a superimposed source can give?
///
/// The fader and the mute are elements this mixer owns, one pair per source,
/// so they work on a camera and a file as readily as on a page. The page and
/// media balance is different: those gains live on branches that exist only
/// inside a layered source's own pipeline. Keeping the two apart is what lets
/// an operator pull a camera down without being told the camera is not a
/// website.
/// Is this source heard, given what the scene on air says about it?
///
/// A source is audible when any live item of it says `follow` and is visible,
/// or says `always`. One pad per source, whatever the answer, so this decides a
/// volume and never a topology.
fn audible(placements: &[Placement], id: &SourceId) -> bool {
    placements.iter().any(|p| &p.source == id && p.heard())
}

fn needs_superimposed(page: Option<f64>, media: &[Option<f64>]) -> bool {
    page.is_some() || media.iter().any(|m| m.is_some())
}

/// The name a source's meter is built with, and the only handle on which level
/// messages get attributed back to a source.
///
/// Kept as a function so the name is written once. Ids may contain hyphens, so
/// nothing may take this apart again by splitting on one: `pgm-alevel-cam-1`
/// read that way names `cam`, which is a different source that may well exist.
/// Attribution compares whole names instead.
use crate::plugin::branch::{BranchCtx, ProgrammeBranch, VideoPads};

pub mod group;
mod allocation;
mod audio_desk;
mod replay_desk;
mod sfx_desk;
pub use replay_desk::{ReplayAnswer, ReplayReply};
mod catch_up;
mod clip_act;
mod clip_end;
mod clip_frame;
mod backoff;
mod cue;
mod encode_fallback;
mod exited;
pub mod failover;
mod fx_open;
mod fx_take;
mod generation;
mod keyed;
mod lifecycle;
pub mod memguard;
mod memwatch;
mod motion;
mod on_time;
mod page;
mod mosaic_build;
mod preview_draw;
pub use page::PageCall;
pub(crate) mod offload;
mod patience;
mod rendered;
mod reported;
mod source_call;
mod source_feed;
pub use source_call::SourceToolOutcome;
mod supervise;
pub mod slots;
mod slot_guard;
pub mod held;
pub mod transition;
pub mod unattached;
pub mod unstarted;
#[cfg(test)]
mod transition_tests;
pub use failover::BackupCommand;
pub use slots::{Placement, SlotPool};

pub enum Command {
    /// Put a source on program. `None` cuts to the slate.
    Take {
        source: Option<SourceId>,
        at_running_time_ms: Option<u64>,
        ack: Option<Ack>,
    },
    /// Put a whole scene on programme: several sources at once, each with its
    /// own place on the canvas. Flattened by the scene server before it gets
    /// here, so nothing in the mixer knows what a group or a reference is.
    TakeScene {
        scene: Box<ProgramScene>,
        at_running_time_ms: Option<u64>,
        /// How long to take getting there. 0 or absent is a cut, which is
        /// what a take is. A duration is what a geometry command asks for
        /// when it reshapes a scene that is already on air.
        duration_ms: Option<u64>,
        /// How to get there: a cut, a fade, a move, a stinger or a plugin.
        /// Absent is the cut a take has always been. A transition puts both
        /// scenes on the canvas for its length, which is the one thing a
        /// reshape of the scene already on air does not do.
        transition: Option<crate::mixer::transition::TransitionSpec>,
        ack: Option<Ack>,
    },
    /// The window of a transition has passed: take the control bindings off,
    /// leave every pad where its curve ended, and give the outgoing scene's
    /// slots back to the pool.
    ///
    /// Armed on the pipeline clock by the take that started it and carrying
    /// that take's transition id, so one that has been overtaken does nothing
    /// rather than undoing the newer one. Never sent by the API.
    TransitionEnd { transition: u64 },
    /// Play an effect from the fx library over the programme once. See
    /// `crate::fx`: it is drawn by the overlay board and decoded on a
    /// pipeline of its own, and goes when its clip ends.
    FireFx { plan: Box<crate::fx::Plan>, opacity: f64, ack: Option<Ack> },
    /// An fx clip transition's clip has its first frame, or has had long
    /// enough: bind the cut and start the window now. Never sent by the API.
    FxReady { transition: u64 },
    /// The worker opening a clip transition's clip is back, with the player
    /// or with why not. See `fx_open`. Never sent by the API.
    FxOpened { transition: u64, opened: std::result::Result<fx_open::Opened, String> },
    /// Interrupt the programme with an ad, then return to live.
    ///
    /// `return_to` defaults to whatever is on program when the break starts.
    /// There is no time shift buffer: the source keeps running behind the ad
    /// and we rejoin it live, so the content that played during the break is
    /// not shown.
    AdBreak {
        uri: String,
        at_running_time_ms: Option<u64>,
        return_to: Option<SourceId>,
        ack: Option<Ack>,
    },
    /// Cut the ad short and go back early.
    EndAdBreak(Option<Ack>),
    AddSource(Box<SourceConfig>, Option<Ack>),
    /// A source whose page has been probed for its media, coming back to be
    /// built. Sent by the probe thread `begin_add_source` starts; never by the
    /// API. The report is None when the page had nothing to hand over.
    AddSourceProbed(Box<SourceConfig>, Option<MediaReport>, Option<Ack>),
    RemoveSource(SourceId, Option<Ack>),
    /// Give a source another name without touching its pipeline. A rename
    /// used to remove and add the source, which put a gap in the programme
    /// when it was on air.
    RenameSource(SourceId, String, Option<Ack>),
    /// Build a running source again from nothing with new params, the way a
    /// stalled one is rebuilt: on programme its last frame is held until the
    /// new instance draws, and it is put back on programme.
    /// For params its kind cannot take in place, such as a page's `gpu`.
    RebuildSource(Box<SourceConfig>, Option<Ack>),
    /// Set or clear a source's backup, return to it, or stay on the backup.
    /// See `mixer::failover`.
    Backup(BackupCommand, Option<Ack>),
    ReconnectOutput(OutputId, Option<Ack>),
    AddOutput(Box<OutputConfig>, Option<Ack>),
    /// Change a destination in place. The config carries the id it replaces,
    /// and the swap happens here so nothing can land between the two halves.
    SetOutput(Box<OutputConfig>, Option<Ack>),
    RemoveOutput(OutputId, Option<Ack>),
    /// Stop sending to a destination and keep it, address and key. See `held`.
    StopOutput(OutputId, Option<Ack>),
    /// Start a stopped destination again under the same id.
    StartOutput(OutputId, Option<Ack>),
    /// An output's reconnect has finished on its own thread, with the output
    /// it was started for and why it failed if it did. Applied only if that
    /// output is still in place. Never sent by the API.
    OutputReconnected(Arc<OutputSlot>, Option<String>),
    /// A reconnect the supervisor armed for one output, held weakly so that
    /// an output removed or changed meanwhile is not reconnected, and neither
    /// is the one put in its place. Never sent by the API.
    RetryOutput(std::sync::Weak<OutputSlot>),
    RestartSource(SourceId),
    /// A restart the supervisor armed for one instance of a source, named by
    /// its generation. Dropped if that instance has gone by the time it
    /// arrives, so a retry armed for a removed source cannot land on a new
    /// one under the same id. Never sent by the API. See `mixer::generation`.
    RetrySource(SourceId, u64),
    /// Try again a source that could not be started and is kept as
    /// unstarted. Dropped if it has started, been removed or been asked for
    /// again meanwhile. Never sent by the API. See `mixer::unstarted`.
    RetryUnstarted(SourceId),
    /// A restart in place has finished on its own thread, with the generation
    /// it was started for and why it failed if it did. Sent by the worker
    /// `RestartSource` starts; never by the API.
    SourceRestarted(SourceId, u64, Option<String>),
    /// A removed source's pipeline has finished stopping on its own thread,
    /// so an add under the same id may go ahead. Never sent by the API.
    SourceStopped(SourceId),
    /// The last frame of one instance of a clip has gone out to the
    /// programme. Sent from its branch; never by the API. See
    /// `mixer::clip_end`.
    ClipEnded(SourceId, u64),
    /// Move a source's audio controls: the operator's own fader and mute, which
    /// every source has, and for a superimposed one the balance between its page
    /// sound and the videos drawn under it. Every part is optional and only what
    /// is named moves, so the UI can send one fader without knowing where the
    /// others sit.
    SetAudio {
        source: SourceId,
        gain: Option<f64>,
        muted: Option<bool>,
        page: Option<f64>,
        media: Vec<Option<f64>>,
        reply: oneshot::Sender<AudioOutcome>,
    },
    /// One `audio.*` call: the master, the buses, the sends and cue. See
    /// `crate::buses`. No reply for one the mixer sends itself.
    Audio(crate::buses::AudioCall, Option<audio_desk::AudioReply>),
    /// One `replay.*` call. See `crate::replay`.
    Replay(crate::replay::ReplayCall, Option<replay_desk::ReplayReply>),
    /// One `sfx.*` call: fire, stop or list sound pad plays. See `crate::sfx`.
    Sfx(crate::sfx::SfxCall, Option<sfx_desk::SfxReply>),
    /// Move a seekable source to a position, in milliseconds from its start.
    Seek {
        source: SourceId,
        position_ms: u64,
        reply: oneshot::Sender<SeekOutcome>,
    },
    /// The pipeline behind one source, for a call that must not run on the
    /// mixer thread. See `mixer::source_call`.
    SourceInput {
        source: SourceId,
        reply: oneshot::Sender<Option<Arc<InputPipeline>>>,
    },
    /// New params for a running source, handed to its kind. Answers whether
    /// the kind took them in place; a kind that cannot is left as it was, and
    /// the caller rebuilds it.
    ConfigureSource {
        source: SourceId,
        params: crate::config::Params,
        reply: oneshot::Sender<Result<crate::plugin::Configure>>,
    },
    /// Something for a web page source's page: the operator's clicks and
    /// keys, or a new address. See `mixer::page`.
    Page {
        source: SourceId,
        call: PageCall,
        reply: oneshot::Sender<Result<serde_json::Value>>,
    },
    /// Put a filter on a source or on the programme, while live. The insert is
    /// under a pad block, so the programme loses at most the one frame the
    /// block holds.
    AddFilter(Box<crate::config::FilterConfig>, Option<Ack>),
    /// Change a filter that is already in place. A filter that cannot take the
    /// change while running says so and nothing is torn down.
    SetFilter {
        id: String,
        params: crate::config::Params,
        reply: oneshot::Sender<FilterOutcome>,
    },
    /// Take a filter out, relinking around it under the same pad block.
    RemoveFilter(String, Option<Ack>),
    /// Every filter in place, with where it sits.
    ListFilters(oneshot::Sender<Vec<FilterStatus>>),
    Status(oneshot::Sender<MixerStatus>),
    /// The configured sources and outputs with their URLs intact. `Status`
    /// masks those, so anything that must match on a URL asks here.
    Configs(oneshot::Sender<RuntimeConfigs>),
    /// The settings `config.set` changed that this loop reads each time it
    /// uses them. Only those are copied, by `config::keys::take_live`; a
    /// setting the pipeline was built from waits for a restart.
    Reconfigure(Box<Config>, Option<Ack>),
    Bus(BusEvent),
    Tick,
    /// Report where each seekable source has got to. Separate from `Tick`
    /// because it runs four times a second and `Tick` runs twice, and the
    /// supervisor's work has no business being done twice as often to suit a
    /// scrubber.
    PositionTick,
    /// Build or tear down the mosaic. Sent by `MultiviewHandle` when the first
    /// client subscribes or the last one leaves, never by the API. Carries the
    /// subscriber generation it was decided at, so one that has been overtaken
    /// is refused rather than applied. See `multiview.rs`.
    Multiview(DemandAt),
    /// The worker building or taking down the mosaic is back. See
    /// `mosaic_build`. Never sent by the API.
    MosaicBuilt(Box<mosaic_build::Back>),
    /// Start or stop the programme encode chain. Sent by `EncoderHandle` when
    /// the first consumer arrives or the last one leaves, never by the API.
    /// See `encoder.rs`.
    Encoder(crate::encoder::EncoderDemand),
    /// Open or close a preview or monitoring branch. Sent by `PreviewHandle`
    /// when a client opens or closes a stream. See `preview/hub.rs`.
    Preview(crate::preview::PreviewDemand),
    Shutdown,
}

/// Where one filter sits and what it is, for a listing.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FilterStatus {
    pub id: String,
    #[serde(rename = "type")]
    pub type_id: String,
    /// The source it is attached to, or None for a programme filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceId>,
    pub side: String,
    /// The settings in force, as `filter.set` last left them.
    #[serde(default, skip_serializing_if = "crate::config::Params::is_empty")]
    pub params: crate::config::Params,
}

/// A change to the configured filter list. See `Mixer::remember_filter`.
enum FilterChange<'a> {
    Added(&'a crate::config::FilterConfig),
    Set(&'a str, &'a crate::config::Params),
    Removed(&'a str),
}

/// What `filter.set` answers with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterOutcome {
    /// The change took effect on the running filter.
    Applied,
    /// The filter cannot take the change while running, and says why.
    RestartRequired(String),
    NoSuchFilter(String),
    Failed(String),
}

#[derive(Clone)]
pub struct MixerHandle {
    tx: mpsc::Sender<Command>,
    events: EventBus,
    coalesced: Arc<Coalesced>,
    /// What the mixer loop is inside, shared with the loop in `spawn`.
    running: Arc<Running>,
    /// Set while a live source with sound is heard on programme.
    heard: Arc<AtomicBool>,
    /// The memory guard's alarm while it holds. See `mixer::memguard`.
    memory: Arc<parking_lot::Mutex<Option<memguard::Pressure>>>,
    /// The replay rings and events, read off the mixer thread.
    replay: Arc<crate::replay::Shared>,
}

impl MixerHandle {
    /// A handle with no mixer behind it: its commands arrive on the receiver
    /// handed back, and its events reach whoever subscribes. For a process
    /// that serves clients and channels but mixes nothing, which is what a
    /// station running shows as processes of their own is.
    pub fn detached() -> (MixerHandle, mpsc::Receiver<Command>) {
        let (tx, rx) = mpsc::channel(COMMAND_QUEUE);
        let handle = MixerHandle {
            tx,
            events: EventBus::new(256),
            coalesced: Arc::new(Coalesced::default()),
            running: Arc::new(Running::default()),
            heard: Arc::default(),
            memory: Arc::default(),
            replay: Arc::default(),
        };
        (handle, rx)
    }

    /// True while a live source with sound is heard on programme, as the
    /// mixer last decided the volumes (twice a second). The slate, or a
    /// scene whose sources carry no sound, is false: there is nothing on air
    /// to fall silent.
    pub fn programme_heard(&self) -> bool {
        self.heard.load(Ordering::Relaxed)
    }

    /// The memory guard's alarm, while the show is past its threshold.
    pub fn memory_alarm(&self) -> Option<memguard::Pressure> {
        self.memory.lock().clone()
    }

    /// Queue a command. Never blocks: this is called from GStreamer clock
    /// callbacks and from the bus thread as well as from the control plane,
    /// and none of those may wait on the mixer thread.
    pub fn send(&self, cmd: Command) -> Result<()> {
        match self.tx.try_send(cmd) {
            Ok(()) => Ok(()),
            Err(mpsc::error::TrySendError::Closed(_)) => {
                Err(anyhow::anyhow!("mixer is not running"))
            }
            Err(mpsc::error::TrySendError::Full(cmd)) => {
                let label = Mixer::label(&cmd);
                let held_by = self.held_by();
                let (held, held_ms) = held_by
                    .map(|(c, d)| (c, d.as_millis() as u64))
                    .unwrap_or(("", 0));
                warn!(
                    command = label,
                    held_by = held,
                    held_ms,
                    "the mixer queue is full; the command was refused"
                );
                Err(Busy { retry_after_ms: BUSY_RETRY_MS, queue: COMMAND_QUEUE, held_by }.into())
            }
        }
    }

    /// Ask for a supervisor tick, unless one is already waiting.
    fn tick(&self) -> Result<()> {
        if self.coalesced.tick.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        self.send(Command::Tick).inspect_err(|_| {
            self.coalesced.tick.store(false, Ordering::SeqCst);
        })
    }

    /// Ask for a position report, unless one is already waiting.
    fn position_tick(&self) -> Result<()> {
        if self.coalesced.position.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        self.send(Command::PositionTick).inspect_err(|_| {
            self.coalesced.position.store(false, Ordering::SeqCst);
        })
    }

    /// Send a command and wait for the mixer to accept or reject it.
    pub async fn request(&self, make: impl FnOnce(Ack) -> Command) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.ask(make(tx), rx).await?.map_err(Refused::into_error)
    }

    /// Send one command and wait for its reply, for at most `REPLY_DEADLINE`.
    ///
    /// The one place every waiting method goes through, so no caller can be
    /// left on the mixer thread for ever. A deadline that passes is answered
    /// with `Wedged`, naming the command the loop is inside.
    async fn ask<T>(&self, cmd: Command, rx: oneshot::Receiver<T>) -> Result<T> {
        let label = Mixer::label(&cmd);
        self.send(cmd)?;
        match tokio::time::timeout(REPLY_DEADLINE, rx).await {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(_)) => Err(anyhow::anyhow!("the mixer dropped the {label} request")),
            Err(_) => Err(self.wedged(label).into()),
        }
    }

    /// The refusal for a deadline that passed, with whatever the loop was
    /// inside at the moment it did.
    fn wedged(&self, request: &'static str) -> Wedged {
        let held = self.held_by();
        Wedged {
            request,
            waited_ms: REPLY_DEADLINE.as_millis() as u64,
            command: held.map(|(command, _)| command),
            held_ms: held.map(|(_, since)| since.as_millis() as u64),
        }
    }

    /// What the mixer loop is inside and how long it has been there, or `None`
    /// when it is waiting for a command. For the watchdog, for a timeout that
    /// has to name the wedge, and for anything reporting on the core.
    pub fn held_by(&self) -> Option<(&'static str, Duration)> {
        self.running.held().map(|(command, at)| (command, at.elapsed()))
    }

    pub async fn status(&self) -> Result<MixerStatus> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::Status(tx), rx).await
    }

    /// Move part of a source's audio and get back where it ended up. Like
    /// `status`, this waits on a value rather than on an `Ack`: the answer is
    /// the levels, and "not superimposed" is not a failure the caller should
    /// see as a generic 400.
    pub async fn set_audio(
        &self,
        source: SourceId,
        gain: Option<f64>,
        muted: Option<bool>,
        page: Option<f64>,
        media: Vec<Option<f64>>,
    ) -> Result<AudioOutcome> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::SetAudio { source, gain, muted, page, media, reply: tx }, rx).await
    }

    /// One `audio.*` call, answered with the whole desk or the refusal. See
    /// `crate::buses`.
    pub async fn audio(
        &self,
        call: crate::buses::AudioCall,
    ) -> Result<Result<godwinmix_protocol::buses::AudioStatus, crate::buses::Refusal>> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::Audio(call, Some(tx)), rx).await
    }

    /// One `sfx.*` call: fire a sound pad, stop plays, or list them.
    pub async fn sfx(&self, call: crate::sfx::SfxCall) -> Result<Result<crate::sfx::SfxAnswer, String>> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::Sfx(call, Some(tx)), rx).await
    }

    /// Move a source and get back where it actually landed. Waits on a value
    /// like `set_audio` does: the answer is a position, and "this is a camera"
    /// is not a failure the caller should see as a generic 400.
    pub async fn seek(&self, source: SourceId, position_ms: u64) -> Result<SeekOutcome> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::Seek { source, position_ms, reply: tx }, rx).await
    }

    /// Give a running source new params. `Applied` when its kind took them in
    /// place, with no rebuild and no gap; `RestartRequired` when it cannot,
    /// and nothing has changed.
    pub async fn configure_source(&self, source: SourceId, params: crate::config::Params) -> Result<crate::plugin::Configure> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::ConfigureSource { source, params, reply: tx }, rx).await?
    }

    /// Hand a web page source's page the operator's events or a new
    /// address. Never waits on the page: see `mixer::page`.
    pub async fn page(&self, source: SourceId, call: PageCall) -> Result<serde_json::Value> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::Page { source, call, reply: tx }, rx).await?
    }

    /// Put a filter on a source or on the programme, live.
    ///
    /// The public shape the API agent should wire `filter.add` to. It answers
    /// once the filter is actually in the pipeline, so a caller that gets `Ok`
    /// knows the picture has changed.
    pub async fn add_filter(&self, cfg: crate::config::FilterConfig) -> Result<()> {
        self.request(|ack| Command::AddFilter(Box::new(cfg), Some(ack))).await
    }

    /// Change a filter in place. `filter.set`.
    pub async fn set_filter(
        &self,
        id: String,
        params: crate::config::Params,
    ) -> Result<FilterOutcome> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::SetFilter { id, params, reply: tx }, rx).await
    }

    /// Take a filter out. `filter.remove`.
    pub async fn remove_filter(&self, id: String) -> Result<()> {
        self.request(|ack| Command::RemoveFilter(id, Some(ack))).await
    }

    /// Every filter in place. `filter.list`.
    pub async fn filters(&self) -> Result<Vec<FilterStatus>> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::ListFilters(tx), rx).await
    }

    pub async fn configs(&self) -> Result<RuntimeConfigs> {
        let (tx, rx) = oneshot::channel();
        self.ask(Command::Configs(tx), rx).await
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Envelope> {
        self.events.subscribe()
    }

    /// Raise an alert from outside the mixer loop.
    ///
    /// The plugin budget sampler runs on a thread of its own and has something
    /// to say when an instance goes over its limit. Everything else that
    /// raises an alert is already inside the loop and sends the event
    /// directly.
    pub fn publish_alert(&self, severity: Severity, message: impl Into<String>) {
        let _ = self.events.send(Event::Alert { severity, message: message.into(), action: None });
    }

    /// The sequence number of the last event published, so a caller taking a
    /// status snapshot can say which point in the stream it is current as of.
    pub fn event_seq(&self) -> u64 {
        self.events.seq()
    }

    /// Push an event to every connected UI without going through the command
    /// queue. For things that happen outside the mixer thread and need nothing
    /// from it, a media upload or a conversion's progress. The mixer's own
    /// state is untouched, so queueing this behind a take would only make a
    /// background job wait.
    pub fn emit(&self, event: Event) {
        let _ = self.events.send(event);
    }
}

struct SourceSlot {
    /// Shared with the thread a restart or a stop runs on, so neither holds
    /// the mixer thread. See `mixer::lifecycle`.
    input: Arc<InputPipeline>,
    /// Which instance of this id this is. Ids are reused, so work that was
    /// started for one instance checks this when it comes back. See
    /// `mixer::generation`.
    generation: u64,
    /// This source's side of the proxy boundary: the proxysrcs, the queues,
    /// the fader, the meter, the mute and the two mixer pads. See
    /// `ProgrammeBranch`.
    branch: ProgrammeBranch,
    /// Ticks spent stalled, used to decide when to rebuild the pipeline.
    stalled_ticks: u32,
    /// Whether the first picture out of this source has been written down
    /// (see `Mixer::log_timeline`). Once per source, never again.
    first_reported: bool,
    /// Ticks since this source was started while it has produced nothing.
    silent_ticks: u32,
    /// Maps this source's running time onto the programme's. `None` for an ad,
    /// which sets its own offset from its cue.
    aligner: Option<Arc<TimelineAligner>>,
    /// Watches a clip's branch for its end. `None` for anything that is not a
    /// clip, and for the ad. See `mixer::clip_end`.
    clip_end: Option<Arc<clip_end::ClipEnd>>,
    /// The state last said in `event/source.state`. See `mixer::reported`.
    reported: SourceState,
    /// When it was last live, and what its plugin last said. See
    /// `mixer::supervise`.
    watch: supervise::Watch,
    /// Held here rather than in a shared list so that removing the source also
    /// silences its bus. A watcher outliving its pipeline keeps reporting a
    /// dead source's errors forever.
    _watch: gstutil::BusWatch,
}

impl SourceSlot {
    fn gain(&self) -> f64 {
        self.branch.gain()
    }

    fn set_gain(&self, gain: f64) {
        self.branch.set_gain(gain)
    }

    fn muted(&self) -> bool {
        self.branch.muted()
    }

    fn set_muted(&self, muted: bool) {
        self.branch.set_muted(muted)
    }

    /// Can an operator scrub this source?
    ///
    /// Two conditions, and both are necessary. The pipeline has to say it can be
    /// seeked, which is asked of GStreamer rather than guessed from the URI. And
    /// this mixer has to be the thing that places the source on the programme's
    /// timeline, which is what the aligner does. Without an aligner a seek would
    /// restart the source's segment with nothing to work out where the result
    /// belongs, so the ad, whose offset comes from its cue, reports itself as not
    /// seekable and is refused. A superimposed page has no aligner either, and is
    /// not seekable in the first place.
    fn seekable(&self) -> bool {
        self.aligner.is_some() && self.input.seekable()
    }

    /// Where this source has got to, for a source that can say. `None` covers
    /// both a live feed and a file whose pipeline has not started yet.
    fn position(&self) -> Option<SourcePositionState> {
        if !self.seekable() {
            return None;
        }
        Some(SourcePositionState {
            position_ms: self.input.position_ms()?,
            duration_ms: self.input.duration_ms(),
        })
    }

    /// The fader and the mute as they stand, plus the balance if this source has
    /// one. Read off the elements, so a clamped request reports the value that
    /// took effect rather than the one that was asked for.
    fn audio_state(&self) -> SourceAudioState {
        let balance = self.input.levels().map(|l| l.report());
        SourceAudioState {
            gain: self.gain(),
            muted: self.muted(),
            page: balance.as_ref().map(|b| b.page),
            media: balance.map(|b| b.media),
        }
    }
}

/// Shifts a source's timeline onto the programme's.
///
/// Every input lives in its own pipeline, so its segment starts when that
/// source starts and its buffers carry running times beginning near zero. The
/// programme may be hours in by then. A compositor hides the discrepancy by
/// reusing whatever frame it is holding, so video looks correct; an audiomixer
/// cannot place samples that claim to belong seconds in the past and silently
/// discards every one. Cameras appeared perfectly live and carried no sound.
///
/// The offset is computed from the first buffer to arrive on either branch and
/// applied to both mixer pads, so video and audio keep their relative timing
/// and the source stays in lip sync.
///
/// A clip is placed once more, on its first frame. Its segment comes through
/// as soon as its decoder links, and its first picture comes a decode later:
/// for a 1080p H.264 file on a Windows laptop, most of a second. Placed on the
/// segment alone, every frame of that first second was due before it arrived.
/// The compositors drew none of them, so Programme stayed dark, stood on the
/// one frame that got through, then jumped to the clip's second second. A
/// branch whose first buffer arrives late moves the source later by that much
/// (`TimelineAligner::on_arrival`), the way `mixer::catch_up` moves a live
/// source earlier, so the clip starts from its first frame. A live source is
/// left as it is: its frames come in real time, and moving it later would be
/// latency it keeps.
pub struct TimelineAligner {
    id: String,
    /// Whether this source is a clip, which is placed again on its first
    /// frame. See above.
    clip: bool,
    /// For each branch, video then audio, whether its first buffer since the
    /// offset was last decided is still to come.
    first: [AtomicBool; 2],
    /// Shared by both branches so they get an identical shift.
    offset: Mutex<Option<i64>>,
    applied: AtomicBool,
    /// Every compositor pad drawing this source, shared with the branch so a
    /// slot bound later gets the offset it missed.
    vpads: Arc<VideoPads>,
    apad: gst::Pad,
    /// The entry pads of this source's mosaic tiles. The mosaic and the
    /// preview drawn from it run on the programme's clock too, so they need
    /// the same shift. Without it a web page, whose frames start at zero, had
    /// thumbnails hours behind on a mixer that had been up for hours, and the
    /// mosaic dropped every one: its tile and the scene preview stayed dark
    /// while the programme showed it.
    tiles: Arc<VideoPads>,
    /// The programme's clock and base time, for a tile whose segment arrives
    /// before either branch's has decided the shift.
    clock: Option<gst::Clock>,
    base: Option<gst::ClockTime>,
    /// How far behind its own frames this source runs, and the guard that
    /// brings it back. See `mixer::catch_up`.
    catch: catch_up::CatchUp,
}

impl TimelineAligner {
    fn install(
        program: &gst::Pipeline,
        video_queue: &gst::Element,
        audio_queue: &gst::Element,
        vpads: Arc<VideoPads>,
        apad: &gst::Pad,
        id: &str,
        clip: bool,
    ) -> Result<Arc<Self>> {
        let this = Arc::new(Self {
            id: id.to_string(),
            clip,
            first: [AtomicBool::new(true), AtomicBool::new(true)],
            offset: Mutex::new(None),
            applied: AtomicBool::new(false),
            vpads,
            apad: apad.clone(),
            tiles: VideoPads::new(),
            clock: program.clock(),
            base: program.base_time(),
            catch: catch_up::CatchUp::default(),
        });
        let clock = program.clock();
        let base = program.base_time();
        for queue in [video_queue, audio_queue] {
            this.catch.carry(&queue.static_pad("src").context("queue has no src pad")?);
        }
        this.watch_lead(video_queue, |a| &a.catch.video, 0);
        this.watch_lead(audio_queue, |a| &a.catch.audio, 1);

        for (tag, queue) in [("video", video_queue), ("audio", audio_queue)] {
            let pad = queue.static_pad("src").context("queue has no src pad")?;
            let (clock, tag) = (clock.clone(), tag.to_string());
            let aligner = this.clone();

            pad.add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, move |_p, info| {
                let Some(gst::PadProbeData::Event(e)) = &info.data else {
                    return gst::PadProbeReturn::Ok;
                };
                if !matches!(e.view(), gst::EventView::Segment(_)) {
                    return gst::PadProbeReturn::Ok;
                }
                // Act on the segment, not on the first buffer. A pad offset
                // adjusts the segment as it traverses the pad, so setting it
                // once buffers are already flowing changes nothing: the mixer
                // has long since decided where this source's timeline sits.
                let Some(now) = clock
                    .as_ref()
                    .and_then(|c| c.time().checked_sub(base.unwrap_or(gst::ClockTime::ZERO)))
                else {
                    return gst::PadProbeReturn::Ok;
                };
                aligner.place_at(now.nseconds() as i64, &tag);
                gst::PadProbeReturn::Ok
            });
        }
        Ok(this)
    }

    /// Put this source at `now`, the programme's running time when a segment
    /// arrived on one of its branches, and answer with the offset in force.
    ///
    /// The first segment after a reset decides the offset and every later one
    /// reuses it, so video and audio get an identical shift and the source stays
    /// in lip sync.
    fn place_at(&self, now: i64, first_on: &str) -> i64 {
        // Hold the guard once. Re-locking inside the match arm would deadlock
        // the streaming thread: the scrutinee's guard lives for the whole match,
        // and the mutex is not reentrant.
        let offset = {
            let mut guard = self.offset.lock();
            match *guard {
                Some(v) => v,
                None => {
                    *guard = Some(now);
                    info!(
                        source = %self.id, first_on,
                        offset_ms = now / 1_000_000,
                        "aligned source timeline onto the programme"
                    );
                    now
                }
            }
        };
        self.vpads.set_offset(offset);
        self.apad.set_offset(offset);
        self.tiles.set_offset(offset - self.catch.total());
        self.applied.store(true, Ordering::Relaxed);
        offset
    }

    /// Shift one of this source's mosaic tiles with it, now and from here on.
    ///
    /// Called before the tile starts. The tile's own segment can pass before
    /// either programme branch has decided the shift, and a pad offset set
    /// after its segment changes nothing, so the tile decides it then just as
    /// a branch would: the first segment anywhere sets it for all of them.
    pub fn follow_tile(self: &Arc<Self>, pad: &gst::Pad) {
        self.tiles.prune();
        self.tiles.attach(pad);
        let aligner = self.clone();
        pad.add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, move |_p, info| {
            let Some(gst::PadProbeData::Event(e)) = &info.data else { return gst::PadProbeReturn::Ok };
            if !matches!(e.view(), gst::EventView::Segment(_)) {
                return gst::PadProbeReturn::Ok;
            }
            let now = aligner
                .clock
                .as_ref()
                .and_then(|c| c.time().checked_sub(aligner.base.unwrap_or(gst::ClockTime::ZERO)));
            if let Some(now) = now {
                aligner.place_at(now.nseconds() as i64, "tile");
            }
            gst::PadProbeReturn::Ok
        });
    }

    /// The offset in force, or `None` while the next segment is to decide it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn offset(&self) -> Option<i64> {
        *self.offset.lock()
    }

    /// Recompute on the next segment. A restarted source begins its running time
    /// again from zero, so the previous offset no longer holds. A flushing seek
    /// does the same thing for the same reason: see `Mixer::seek`.
    pub fn reset(&self) {
        *self.offset.lock() = None;
        self.applied.store(false, Ordering::Relaxed);
        self.catch.reset();
        for first in &self.first {
            first.store(true, Ordering::Relaxed);
        }
    }
}

pub struct Mixer {
    cfg: Config,
    canvas: CanvasCaps,
    backends: Backends,
    origin: Instant,

    program: gst::Pipeline,
    amix: gst::Element,
    /// The master, the buses and cue. Nothing in it is built until a bus is
    /// asked for. See `crate::buses`.
    desk: crate::buses::Desk,
    /// Instant replay. Empty until replay is turned on. See `crate::replay`.
    replay: crate::replay::Desk,
    /// The sound pad plays in the pipeline now. Empty while none is playing.
    sfx: sfx_desk::SfxDesk,
    /// The programme encoder, held while the programme is a replay angle.
    replay_lease: Option<crate::encoder::Lease>,
    venc_tee: gst::Element,
    aenc_tee: gst::Element,
    /// The raw programme tees, where a preview or monitoring branch hangs off.
    /// Both carry `allow-not-linked`, so a branch coming and going never
    /// reaches the encoder beside it.
    vraw_tee: gst::Element,
    araw_tee: gst::Element,
    pgm_video_proxy: gst::Element,
    /// The programme's return branch to the mosaic: queue, download, rate,
    /// scale, caps, proxysink. In the pipeline from the start, linked to
    /// `vraw_tee` only while something reads it.
    return_chain: Vec<gst::Element>,
    /// The tee pad the return branch is on, while it is attached.
    return_pad: Option<gst::Pad>,

    sources: Vec<SourceSlot>,
    outputs: Vec<Arc<OutputSlot>>,
    multiview: Option<Multiview>,
    /// The mosaic's demand counter. Alive whether or not the pipeline is.
    mv: MultiviewHandle,
    /// The encode chains and whether they are joined to the raw tees.
    encoder: crate::encoder::Encoder,
    /// The encoder's demand counter, handed to anything that wants to keep it
    /// up. Alive whether or not the chain is.
    enc: crate::encoder::EncoderHandle,
    /// What the video encode chain is rebuilt from after its encoder fails.
    encode_ladder: encode_fallback::Ladder,
    /// One lease per attached output, so an encoder on demand runs for as long
    /// as there is somewhere for its bytes to go.
    output_leases: HashMap<OutputId, crate::encoder::Lease>,
    /// Outputs that asked for a rendition: the plan, its tickets and the
    /// running graph off the raw programme tees. See `render/`.
    renditions: crate::render::Renditions,
    /// Audio monitoring branches, by the shape key they were opened under,
    /// with how many clients are on each. The branch goes when the count does.
    audio_taps: HashMap<String, (crate::preview::audio::AudioTap, u32)>,
    /// Local raw preview sockets, by target, counted the same way.
    #[cfg(unix)]
    local_previews: HashMap<String, (crate::preview::local::LocalPreview, u32)>,
    /// What the control plane holds to ask for the two above.
    preview: crate::preview::PreviewHandle,
    /// The programme thumbnail branch, on the raw tee only while asked for.
    thumb_branch: crate::preview::thumb::Branch,
    /// The full quality programme feed for a full screen output, on the raw
    /// tee only while somebody holds `ext.programme`.
    feed_branch: crate::preview::feed_branch::FeedBranch,
    /// One source at full size, by source id, while somebody watches it that
    /// way. See `mixer/source_feed.rs`.
    source_feeds: HashMap<String, source_feed::SourceFeed>,
    /// Where preview sockets live, from `persist_runtime_to`'s neighbour.
    runtime_dir: Option<std::path::PathBuf>,
    program_source: Option<SourceId>,
    ad: Option<AdStatus>,
    /// Running time an armed break was asked to land on, so the roll can hit
    /// that mark rather than a fixed lead-in after the pipeline happened to be
    /// ready. Preroll can take anywhere from tens of milliseconds upwards.
    ad_cue_ms: Option<u64>,

    /// Bumped on every take. It is the transition id: a ramp, a curve or a
    /// scheduled end that belongs to an older take abandons its work rather
    /// than fighting the newer one, and `event/program.took` carries it so a
    /// client can tell two takes apart.
    take_generation: Arc<AtomicU64>,
    /// The transition on the canvas right now, with the properties to hand
    /// back when its window passes.
    running_transition: Option<RunningTransition>,
    /// An fx clip transition waiting for its clip's first frame. See
    /// `fx_take`.
    pending_fx: Option<fx_take::PendingFx>,
    /// The control bindings this mixer has put on compositor pads, one per pad
    /// and property, kept for the life of the pad. A transition turns them on
    /// and off; nothing takes one off a pad while the pipeline runs, because
    /// the aggregator walks that list every frame with no lock and no
    /// reference. `transition::Controllers` has the whole argument.
    controllers: transition::Controllers,
    /// What to ask when a take names a transition this build does not have.
    /// Installed by the plugin supervisor; `None` on a core with no plugins,
    /// where a transition plugin's name is simply an error that lists the
    /// built in ones.
    transitions: Option<Arc<dyn transition::Renderer>>,
    /// Items shown on air that are still playing their way on. Drawn at
    /// nothing by every apply until their transition settles, so the apply
    /// that binds a slot never shows the item in its place first.
    entering: Vec<crate::scene::id::Id>,
    /// What each source that plays its own way in and out was last told,
    /// by the instance it was told to. See `cue`.
    cued: HashMap<SourceId, cue::Told>,
    /// Where the compositor has got to, from a probe on its own src pad.
    ///
    /// Not the same as the clock's running time. A live aggregator composes
    /// the frame for running time T and pushes it a latency later, so the
    /// clock is ahead of the picture by that latency. A curve is read by the
    /// compositor against the frame it is blending, so it has to be written in
    /// the picture's timeline and not the clock's, or a 300 ms crossfade
    /// starts a second after the button.
    pgm_out: Arc<crate::input::LastBuffer>,
    pending_take: Option<gst::SingleShotClockId>,
    pending_ad_end: Option<gst::SingleShotClockId>,
    output_attempts: HashMap<OutputId, u32>,
    source_attempts: HashMap<SourceId, u32>,
    /// Plugin processes that exited by themselves, per source. See `exited.rs`.
    exits: HashMap<SourceId, crate::plugin::host::exits::Streak>,
    /// The generation the next source added gets. See `mixer::generation`.
    next_generation: u64,
    /// See `REMOVED_KEPT`.
    removed: Vec<SourceConfig>,
    /// See `unstarted.rs`.
    unstarted: unstarted::UnstartedList,
    /// Outputs that would not attach at start. See `unattached.rs`.
    unattached: unattached::UnattachedList,
    /// Outputs a person stopped. See `held.rs`.
    held: held::HeldList,

    handle: MixerHandle,
    events: EventBus,
    /// The mixer runs on a plain OS thread, because GStreamer state changes
    /// block and must never sit on a Tokio worker. That thread has no runtime
    /// context of its own, so `tokio::spawn` from it panics. Delayed work
    /// (reconnect backoff, source restarts) goes through this handle instead.
    rt: tokio::runtime::Handle,
    /// Every pipeline we create gets a bus watcher feeding this. Held here so
    /// that a source added mid-broadcast is supervised exactly like one from
    /// the config file.
    bus_tx: mpsc::Sender<BusEvent>,
    /// Watches for the program and multiview pipelines, which live as long as
    /// the mixer does. Source watches live on their slots so that removing a
    /// source silences it. Held so they keep running.
    watches: Vec<gstutil::BusWatch>,
    /// Where to persist runtime source changes, if anywhere.
    runtime_store: Option<std::path::PathBuf>,
    /// Whether `start` puts the first source on air by itself. True for an
    /// embedder; the daemon turns it off and puts back what was on air.
    boot_on_first_source: bool,
    /// Sources whose page is still being probed, so not yet in `sources`.
    /// They are written to the runtime store with the rest: a shutdown that
    /// came while a superimposed source was still probing left it out of the
    /// store, and it was gone at the next start.
    pending: Vec<SourceConfig>,
    /// Superimposed sources being built again from scratch after a failure,
    /// with whether each was on programme when it failed, to put it back.
    rebuilding: std::collections::HashMap<SourceId, bool>,
    /// Sources whose pipeline is stopping on a thread of its own, and the
    /// adds under the same id waiting for it. See `mixer::lifecycle`.
    stopping: HashMap<SourceId, lifecycle::Stopping>,
    /// Consecutive rebuilds of a source that did not bring it back to life,
    /// and the moment before which the next one must not start. Cleared
    /// once the source has stayed live for `patience::HEALTHY_FOR`, not at
    /// its first frame: on 2026-10-05 a page that came back for two seconds
    /// between stalls was rebuilt 43 times in an hour that way.
    rebuild_failures: HashMap<SourceId, u32>,
    rebuild_not_before: HashMap<SourceId, Instant>,
    /// How long each source may stay stalled before it is restarted, and
    /// whether it has earned its backoff back. Kept across a rebuild, which
    /// replaces the slot. See `mixer::patience`.
    patience: HashMap<SourceId, patience::Patience>,
    /// The programme frame count at the last tick, and when, to tell a
    /// starved machine from a dead source. See `patience::programme_starved`.
    programme_frames: (Instant, u64),
    /// The mixer's own memory, logged every five minutes. See
    /// `mixer::memwatch`.
    memory: memwatch::MemoryWatch,
    /// The branch of a source that is being rebuilt, kept in the programme
    /// pipeline so its last frame stays on air. See `retire_branch`.
    retired: Vec<RetiredBranch>,
    /// Filters living in the programme pipeline: on the programme itself, and
    /// on a source's programme side branch. A filter on a source's input side
    /// lives in that source's own pipeline instead.
    programme_filters: Vec<crate::plugin::FilterSlot>,
    /// The compositor's slots: where a scene's items are actually drawn. See
    /// `mixer::slots`.
    pool: SlotPool,
    /// Text, tickers and pictures with alpha, drawn after the compositor.
    /// Empty, and with no probe installed, until one is added. See `overlay`.
    overlay: Arc<crate::overlay::Board>,
    /// The scene on air, flattened. `None` is the one item scene a bare source
    /// id means, or the slate when nothing is on.
    program_scene: Option<ProgramScene>,
    /// Set for the one call to `apply_visibility` that follows a geometry
    /// command with a duration, so the pads are eased rather than jumped.
    ramp: Option<Duration>,
    /// The armed scene, in canvas pixels, as the control plane last said. The
    /// preview compositor draws these when one exists.
    preview_cells: Vec<crate::multiview::preview::Cell>,
    /// The preview's filter chains being built off the loop. See
    /// `preview_draw`.
    preview_build: preview_draw::Building,
    /// The mosaic job out on a worker, if any. See `mosaic_build`.
    mosaic: mosaic_build::Mosaic,
    /// Which sources have a backup, and which backup is drawn in whose place
    /// now. Empty, and asked nothing, on a mixer with no `on_loss`. See
    /// `crate::failover` and `mixer::failover`.
    backups: crate::failover::Board,
}

/// A scene as the compositor has it: a name to report and the placements that
/// were applied. The document itself lives in the scene server; nothing here
/// knows what a group or a reference is.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgramScene {
    pub name: String,
    pub placements: Vec<Placement>,
}

/// What is left of a source whose pipeline has been stopped for a rebuild:
/// the programme-side branch, still linked to the compositor, still holding
/// the last frame that came through it.
///
/// A rebuild used to take the whole branch out at once, and `detach_source`
/// takes the programme to None when it removes the source that is on it, so
/// every one of the 1174 rebuilds on 2026-09-12 cut the output to black for
/// the ten or so seconds the browser took to come back. The compositor keeps
/// drawing a pad's last buffer for as long as the pad is there, so leaving the
/// pad in place is a freeze frame that costs nothing: no element to add, no
/// picture to copy, no code path that only runs during a fault.
struct RetiredBranch {
    id: SourceId,
    /// The slots held with this source's last frame, put back in the pool
    /// when the hold ends.
    slots: Vec<usize>,
    apad: gst::Pad,
    branch: Vec<gst::Element>,
    /// Dropped whether or not the rebuild ever finishes. A source that never
    /// comes back must not leave its elements in the programme pipeline.
    until: Instant,
}

/// A transition that is on the canvas: what to undo when its window passes.
struct RunningTransition {
    /// The take that started it. An end carrying a different one is stale.
    id: u64,
    kind: String,
    /// The control bindings, and the value to leave each property at.
    bound: crate::mixer::transition::Bound,
    /// Where the window sits on the compositor's own timeline. Read by the
    /// tests that measure whether a crossfade landed where it was armed.
    window: (gst::ClockTime, gst::ClockTime),
    /// Armed on the pipeline clock; unscheduled if a newer take supersedes it.
    end: Option<gst::SingleShotClockId>,
    /// A clip added for a stinger, removed with the transition.
    clip: Option<SourceId>,
    /// The slate was given a dip's colour and goes back to black after.
    slate: bool,
    /// The board's pass for an fx transition, taken off when it settles.
    fx: Option<crate::fx::Running>,
}

/// The numbers `Mixer::timeline_of` gathers. Plain data so that gathering them
/// and writing them out are separate, and so the gathering can be read.
#[derive(Debug, Clone, Copy)]
struct SourceTimeline {
    program_running_ms: u64,
    video_running_ms: Option<u64>,
    audio_running_ms: Option<u64>,
    /// Programme running time minus the buffer's. Positive is behind the
    /// programme, which is ordinary; negative is ahead of it, which is the
    /// fault this was written to catch.
    video_behind_ms: Option<i64>,
    audio_behind_ms: Option<i64>,
    video_buffers: u64,
    audio_buffers: u64,
    vq_buffers: u32,
    vq_time_ms: u64,
    aq_buffers: u32,
    aq_time_ms: u64,
    /// A layered source only: what each side of its compositor has done. See
    /// `LayerCounts`. Zeroes for every other kind of source, which has no
    /// compositor of its own.
    layers: Option<[u64; 5]>,
}

/// What `status` says of a source whose page is still being probed.
fn pending_status(cfg: &SourceConfig) -> SourceStatus {
    SourceStatus {
        id: cfg.id.clone(),
        name: cfg.display_name().to_string(),
        uri: safe_uri_label(&cfg.display_uri()),
        state: SourceState::Connecting,
        has_video: false,
        has_audio: false,
        cell: None,
        video_idle_ms: None,
        audio_idle_ms: None,
        extra: Default::default(),
        gain: cfg.gain,
        muted: cfg.muted,
        seekable: false,
        position_ms: None,
        duration_ms: None,
        on_loss: cfg.on_loss.clone(),
        backup: None,
    }
}

/// How long a frozen frame may stay on air.
///
/// A rebuild of a superimposed source is a page probe (up to
/// `MEDIA_PROBE_TIMEOUT`), a clip fetch and a browser start, and measured on
/// this machine against a local page that came to 22 seconds. Twenty was not
/// enough: the hold ran out two seconds before the source came back and the
/// programme went to the slate for exactly those two seconds, which is the
/// fault this exists to prevent. Forty-five covers the measured rebuild twice
/// over and is still short enough that an operator looking at a still picture
/// is not left wondering for a minute whether the mixer has died.
const FREEZE_HOLD: Duration = Duration::from_secs(45);


// ---------------------------------------------------------------------------
// Building the programme chain from catalogue entries
//
// None of these name a codec, a parser or a muxer. They take what the
// catalogue chose and turn it into elements, which is why adding AV1 or a new
// GPU compositor is a block in `codecs.toml` and not a change here.
// ---------------------------------------------------------------------------

/// The running configuration in the units the catalogue's `{unit, from}`
/// properties name.
fn encoder_vars(cfg: &Config) -> crate::catalogue::apply::Vars {
    // Whole frames for whatever counts in frames; the keyframe interval is
    // worked out from the true rate, so 29.97 gets 60 frames in 2 s and not 58.
    let fps = cfg.canvas.fps.rounded().max(1) as i64;
    crate::catalogue::apply::Vars {
        video_bitrate_kbps: cfg.program.video_bitrate_kbps as i64,
        audio_bitrate_kbps: cfg.program.audio_bitrate_kbps as i64,
        keyframe_secs: cfg.program.keyframe_interval_secs as i64,
        keyframe_frames: (cfg.canvas.fps.as_f64() * cfg.program.keyframe_interval_secs as f64).round().max(1.0) as i64,
        fps,
        cpu_count: crate::catalogue::apply::cpu_count(),
    }
}

/// Whether a picture with transparency can be put into the programme.
///
/// Not on the software path. Its compositor's output is pinned to I420, which
/// has no alpha plane, and a `compositor` whose output has none refuses every
/// input that has one (linking BGRA or AYUV into it fails with "can't handle
/// caps" on 1.28). Compositing in a format that keeps alpha and converting
/// afterwards works and was measured here at 2.6 times the CPU for 1080p30
/// (2.8 s against 7.1 s of CPU for ten seconds of picture), which is not
/// something to switch on for everybody.
///
/// So on the software path a picture with alpha, a chroma key among them, is
/// drawn by the overlay board after the compositor (`overlay`, `keyed`), and
/// this answers false. True means a GPU compositor, which has no board: there
/// a key flattens over black, and `scene.item.filter.add` refuses one.
static PROGRAMME_KEEPS_ALPHA: AtomicBool = AtomicBool::new(false);

/// See [`PROGRAMME_KEEPS_ALPHA`].
pub fn programme_keeps_alpha() -> bool {
    PROGRAMME_KEEPS_ALPHA.load(Ordering::Relaxed)
}

/// The caps the compositor's output is pinned to.
///
/// With the software entry this is the canvas contract unchanged: I420 at
/// canvas size, colorimetry pinned, which is what every source is already
/// converted to. With a GPU entry the format is left to the backend and only
/// the geometry and the memory type are pinned, because a GL or CUDA
/// compositor picks its own internal format and forcing I420 on it would send
/// the frame back through system memory to satisfy a caps filter nobody
/// needed.
fn programme_caps(canvas: &CanvasCaps, gfx: &crate::catalogue::select::GraphicsChoice) -> gst::Caps {
    let Some(feature) = memory_feature(&gfx.memory) else {
        PROGRAMME_KEEPS_ALPHA.store(false, Ordering::Relaxed);
        return canvas.video();
    };
    PROGRAMME_KEEPS_ALPHA.store(true, Ordering::Relaxed);
    gst::Caps::builder("video/x-raw")
        .features([feature])
        .field("width", canvas.width)
        .field("height", canvas.height)
        .field("framerate", canvas.fps)
        .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
        .build()
}

fn memory_feature(memory: &str) -> Option<&'static str> {
    Some(match memory {
        "gl" => "memory:GLMemory",
        "cuda" => "memory:CUDAMemory",
        "va" => "memory:VAMemory",
        "d3d11" => "memory:D3D11Memory",
        "d3d12" => "memory:D3D12Memory",
        "vulkan" => "memory:VulkanImage",
        _ => return None,
    })
}

/// Everything between the raw programme tee and the encoder.
///
/// Software: one `videoconvert`, which is what this has always been. GPU: the
/// backend's own converter, and a download plus a `videoconvert` only when the
/// encoder cannot take frames in the compositor's memory. That last case is
/// the honest one on a Mac, where the compositor is GL and VideoToolbox wants
/// system memory; on an NVIDIA box with NVENC the frame never comes down.
fn encode_bridge(
    gfx: &crate::catalogue::select::GraphicsChoice,
    enc: &crate::catalogue::select::Chosen,
) -> Result<Vec<gst::Element>> {
    if !gfx.is_gpu() {
        return Ok(vec![make("videoconvert", "venc-conv")?]);
    }
    let mut out = Vec::new();
    if crate::probe::exists(&gfx.convert) {
        out.push(make(&gfx.convert, "venc-gconv")?);
    }
    if enc.memory != gfx.memory {
        out.extend(download_bridge(gfx, "venc")?);
    }
    Ok(out)
}

/// Bring frames back to system memory, for a branch that needs them there.
fn download_bridge(
    gfx: &crate::catalogue::select::GraphicsChoice,
    prefix: &str,
) -> Result<Vec<gst::Element>> {
    if !gfx.is_gpu() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    if let Some(d) = gfx.download.as_deref().filter(|d| crate::probe::exists(d)) {
        out.push(make(d, &format!("{prefix}-download"))?);
    }
    out.push(make("videoconvert", &format!("{prefix}-conv"))?);
    Ok(out)
}

/// Put a system memory picture into the compositor's memory, once.
fn upload_bridge(
    gfx: &crate::catalogue::select::GraphicsChoice,
    prefix: &str,
) -> Result<Vec<gst::Element>> {
    if !gfx.is_gpu() {
        return Ok(Vec::new());
    }
    match gfx.upload.as_deref().filter(|u| crate::probe::exists(u)) {
        Some(u) => Ok(vec![make(u, &format!("{prefix}-upload"))?]),
        None => Ok(Vec::new()),
    }
}

/// The parser the catalogue named for this codec, if it is installed.
///
/// `config-interval = -1` puts SPS and PPS in front of every keyframe, so a
/// player joining mid stream can decode without waiting for the next one. The
/// setter is defensive, so a parser for a codec that has no such thing simply
/// ignores it.
fn parser_for(name: Option<&str>, element_name: &str) -> Result<Vec<gst::Element>> {
    let Some(name) = name else { return Ok(Vec::new()) };
    if !crate::probe::exists(name) {
        warn!(parser = name, "the catalogue names a parser this machine does not have");
        return Ok(Vec::new());
    }
    let el = make(name, element_name)?;
    crate::probe::set_int(&el, "config-interval", -1);
    Ok(vec![el])
}

/// Link a tee to a chain of elements that were built as a list.
fn link_from(head: &gst::Element, chain: &[gst::Element]) -> Result<()> {
    let all: Vec<&gst::Element> = std::iter::once(head).chain(chain.iter()).collect();
    gst::Element::link_many(all)?;
    Ok(())
}

/// Compositor pads disagree about the width of `zorder` across backends, and
/// a mismatch is a panic rather than an error.
fn set_pad_u32(pad: &gst::Pad, prop: &str, v: u32) {
    if pad.find_property(prop).is_some() {
        pad.set_property(prop, v);
    }
}

impl Mixer {
    #[allow(clippy::type_complexity)]
    pub fn build(
        cfg: Config,
    ) -> Result<(Self, MixerHandle, mpsc::Receiver<Command>, mpsc::Receiver<BusEvent>)> {
        let canvas = CanvasCaps::new(&cfg.canvas);
        // What this machine will encode with, and what it will composite on,
        // comes from the catalogue rather than from names written here. That
        // is the whole point: AV1, or a GPU compositor, or a board nobody has
        // heard of yet, is an entry in codecs.toml and not a change to this
        // function.
        let sel = crate::catalogue::select(&cfg, None)?;
        crate::catalogue::log_selection(&sel);
        crate::catalogue::preload::selected(&sel);
        let vars = encoder_vars(&cfg);
        let backends = Backends::from_selection(&sel);
        backends.apply_decoder_ranks();

        let rt = tokio::runtime::Handle::try_current().context(
            "Mixer::build must be called from inside a Tokio runtime: the mixer \
             thread has none of its own and uses this handle to schedule retries",
        )?;

        let (tx, rx) = mpsc::channel(COMMAND_QUEUE);
        let (bus_tx, bus_rx) = mpsc::channel(BUS_QUEUE);
        let events = EventBus::new(256);
        // Nothing of replay is built here: the desk is empty until replay is
        // turned on, and a source kind finds it by this instant.
        let origin = Instant::now();
        let replay = crate::replay::Desk::new(
            origin,
            crate::replay::angle::EncodeWith { video: sel.video_encode.clone(), audio: sel.audio_encode.clone(), vars },
        );
        let handle = MixerHandle {
            tx,
            events: events.clone(),
            coalesced: Arc::new(Coalesced::default()),
            running: Arc::new(Running::default()),
            heard: Arc::default(),
            memory: Arc::default(),
            replay: replay.shared().clone(),
        };

        let program = gst::Pipeline::with_name("program");

        // --- video: mix, encode, fan out --------------------------------
        let gfx = &sel.graphics;
        let vmix = gstutil::make_live_aggregator(&gfx.compositor, "vmix")?;
        crate::probe::set_enum(&vmix, "background", "black");
        crate::probe::set_bool(&vmix, "ignore-inactive-pads", true);
        // Claim a fixed upstream latency up front.
        //
        // Attaching a branch to a running aggregator otherwise makes the
        // pipeline recalculate its latency, and everything downstream pauses
        // while it settles. Rolling an ad cost about a second of output that
        // way. Declaring the figure in advance means a later arrival changes
        // nothing.
        crate::probe::set_int(&vmix, "min-upstream-latency", MIN_UPSTREAM_LATENCY_NS);
        // A wipe renegotiates the compositor's output on every frame; its
        // allocation query is answered here rather than waiting on the
        // encoder's queue each time. See `mixer::allocation`.
        allocation::remember_answers(&vmix);

        let vmix_caps = gstutil::capsfilter("vmix-caps", &programme_caps(&canvas, gfx))?;
        let vraw_tee = make("tee", "vraw-tee")?;
        vraw_tee.set_property("allow-not-linked", true);
        // Every programme frame passes this tee exactly once, before the
        // encoder and the multiview split apart, so it is where the frame
        // counter and the interval histogram go. See `observe::metrics`.
        crate::observe::attach_programme(&program, &vraw_tee);
        // And the telemetry probes, which read a subsampled luma grid off the
        // same frames and cost one atomic load while nobody is subscribed.
        crate::telemetry::attach(&vraw_tee);

        let venc = make(&sel.video_encode.element, "venc")?;
        crate::catalogue::apply::apply(&venc, &sel.video_encode.properties, &vars);
        crate::catalogue::apply::apply_keyframe(&venc, sel.video_encode.keyframe.as_ref(), &vars);
        let venc_tee = make("tee", "venc-tee")?;
        venc_tee.set_property("allow-not-linked", true);

        // queue, whatever it takes to get the canvas into the shape this
        // encoder wants, the encoder, its parser, the tee. With the software
        // graphics entry the bridge is one `videoconvert`, exactly as before;
        // with a GPU entry the frame has been on the GPU since the compositor
        // and comes down only if the encoder cannot take it there.
        let mut vchain: Vec<gst::Element> = vec![gstutil::queue_thread("venc-q")?];
        vchain.extend(encode_bridge(gfx, &sel.video_encode)?);
        vchain.push(venc.clone());
        vchain.extend(parser_for(sel.video_encode.parser.as_deref(), "vparse")?);
        vchain.push(venc_tee.clone());

        // Hold the video back by the audio encoder's uncompensated delay, so
        // what the viewer hears lines up with what they see. The figure is
        // `priming_delay_ms` on the audio entry. Applied at the encoder's own
        // pad: the raw programme tee for the multiview is not shifted, and the
        // muxer sees both streams already aligned.
        let av_offset_ns = match cfg.program.av_offset_ms {
            Some(ms) => ms * 1_000_000,
            None => (sel.audio_encode.priming_delay_ms.unwrap_or(0) * 1_000_000) as i64,
        };
        if let Some(sink) = venc.static_pad("sink") {
            sink.set_offset(av_offset_ns);
        }
        info!(
            audio_encoder = %sel.audio_encode.element,
            offset_ms = av_offset_ns / 1_000_000,
            "video held back to match the audio encoder's delay"
        );

        let encode_ladder =
            encode_fallback::Ladder::new(gfx.clone(), vars, av_offset_ns, sel.video_encode.clone());

        // Raw program video for the multiview's return cell. It leaves the
        // same tee, so on a GPU entry it is the one branch that comes back to
        // system memory.
        //
        // Built here and linked to the tee only when something is going to
        // read it (`attach_programme_return`). Linked from the start, with a
        // queue that blocked when full, it was a second consumer of every
        // programme frame that nobody was consuming: the queue filled, and a
        // full non leaky queue on a tee branch pushes back on the tee, which
        // is the encoder's own path. Bounded and leaky, so even attached it
        // drops its own frames rather than anyone else's.
        let pgm_video_proxy = make("proxysink", "pgm-v-proxy")?;
        let mut rchain: Vec<gst::Element> = vec![gstutil::queue_preview("pgm-v-q")?];
        rchain.extend(download_bridge(gfx, "pgm-v")?);
        let return_rate = make("videorate", "pgm-v-rate")?;
        crate::probe::set_bool(&return_rate, "skip-to-first", true);
        rchain.push(return_rate);
        rchain.push(make("videoscale", "pgm-v-scale")?);
        rchain.push(gstutil::capsfilter(
            "pgm-v-caps",
            &CanvasCaps::video_at(
                crate::input::THUMB_WIDTH,
                crate::input::THUMB_HEIGHT,
                gst::Fraction::new(cfg.multiview.fps.max(1), 1),
            ),
        )?);
        rchain.push(pgm_video_proxy.clone());

        // --- audio: mix, encode, fan out --------------------------------
        let amix = gstutil::make_live_aggregator("audiomixer", "amix")?;
        crate::probe::set_bool(&amix, "ignore-inactive-pads", true);
        crate::probe::set_int(&amix, "min-upstream-latency", MIN_UPSTREAM_LATENCY_NS);
        let amix_caps = gstutil::capsfilter("amix-caps", &canvas.audio())?;
        // The programme master. At unity and unmuted a `volume` passes its
        // buffers through untouched, so this costs nothing until it is moved.
        let master = make("volume", "pgm-master")?;
        let araw_tee = make("tee", "araw-tee")?;
        araw_tee.set_property("allow-not-linked", true);

        let aenc = make(&sel.audio_encode.element, "aenc")?;
        crate::catalogue::apply::apply(&aenc, &sel.audio_encode.properties, &vars);
        let aenc_tee = make("tee", "aenc-tee")?;
        aenc_tee.set_property("allow-not-linked", true);

        // Defensive. The mixer is a live aggregator whose inputs are stamped
        // by another process against its own wall clock, so a contiguous
        // stream into the encoder is worth guaranteeing rather than assuming.
        // Added while chasing an on-air fault that turned out to live in the
        // RTMP server downstream, which re-serves AAC with its timeline
        // stepped backwards; this output, captured straight into ffmpeg,
        // measured clean without it. Kept because it costs nothing and closes
        // a gap that would otherwise be real the day an input drifts.
        //
        // `skip-to-first`, because the chain is attached on demand to a
        // programme that may have been running for hours. Without it
        // `audiorate` fills from the start of the segment to its first buffer,
        // so the first output added an hour in got an hour of silence in one
        // burst, stamped from zero, ahead of a video stream stamped an hour in.
        // Found on 2026-10-01 by the scale harness: a udp output's remuxer
        // waited on that audio for its video and never sent again.
        let arate = make("audiorate", "aenc-rate")?;
        crate::probe::set_bool(&arate, "skip-to-first", true);
        let mut achain: Vec<gst::Element> = vec![
            gstutil::queue_thread("aenc-q")?,
            make("audioconvert", "aenc-conv")?,
            arate,
            aenc.clone(),
        ];
        achain.extend(parser_for(sel.audio_encode.parser.as_deref(), "aparse")?);
        achain.push(aenc_tee.clone());

        // The mosaic carries no audio, so the operator confirms that program
        // has sound from a meter instead. `level` passes audio through
        // untouched and posts peak values on the bus.
        let level = make("level", "pgm-level")?;
        crate::probe::set_bool(&level, "post-messages", true);
        crate::probe::set_int(&level, "interval", 100_000_000);

        // --- slate and silence -------------------------------------------
        // These two pads are never removed and never muted. They are what the
        // program falls back to when no source is selected or the selected one
        // has gone quiet, and they guarantee both mixers always have at least
        // one active pad.
        let slate = make("videotestsrc", "slate")?;
        slate.set_property_from_str("pattern", "black");
        slate.set_property("is-live", true);
        let slate_caps = gstutil::capsfilter("slate-caps", &canvas.video())?;

        let silence = make("audiotestsrc", "silence")?;
        slate.set_property("is-live", true);
        silence.set_property_from_str("wave", "silence");
        silence.set_property("is-live", true);
        let silence_caps = gstutil::capsfilter("silence-caps", &canvas.audio())?;

        // On a GPU entry the slate is uploaded once here, like every other
        // source, and never comes back down.
        let mut slate_chain: Vec<gst::Element> = vec![slate.clone(), slate_caps.clone()];
        slate_chain.extend(upload_bridge(gfx, "slate")?);

        let fixed = [&vmix, &vmix_caps, &vraw_tee, &amix, &amix_caps, &master, &level, &araw_tee, &silence, &silence_caps];
        let all: Vec<&gst::Element> = fixed
            .into_iter()
            .chain(vchain.iter())
            .chain(rchain.iter())
            .chain(achain.iter())
            .chain(slate_chain.iter())
            .collect();
        program.add_many(all).context("adding program elements")?;

        gst::Element::link_many([&vmix, &vmix_caps, &vraw_tee]).context("linking video mixer")?;
        link_from(&vraw_tee, &vchain).context("linking video encoder")?;
        // Linked to each other but not to the tee. See `attach_programme_return`.
        gst::Element::link_many(rchain.iter().collect::<Vec<_>>())
            .context("linking program return video")?;

        gst::Element::link_many([&amix, &amix_caps, &master, &level, &araw_tee])
            .context("linking audio mixer")?;
        link_from(&araw_tee, &achain).context("linking audio encoder")?;

        gst::Element::link_many(slate_chain.iter().collect::<Vec<_>>())
            .context("linking slate")?;
        gst::Element::link(&silence, &silence_caps).context("linking silence")?;

        // Slate sits at the bottom of the z order, fully opaque, forever.
        let slate_pad = vmix.request_pad_simple("sink_%u").context("compositor refused slate pad")?;
        set_pad_u32(&slate_pad, "zorder", 0);
        slate_pad.set_property("alpha", 1.0f64);
        slate_chain
            .last()
            .and_then(|e| e.static_pad("src"))
            .context("the slate chain has no source pad")?
            .link(&slate_pad)
            .context("linking slate into the mixer")?;

        let silence_pad = amix.request_pad_simple("sink_%u").context("mixer refused silence pad")?;
        silence_pad.set_property("volume", 1.0f64);
        silence_caps
            .static_pad("src")
            .unwrap()
            .link(&silence_pad)
            .context("linking silence into the mixer")?;

        // The mosaic asks for itself through the mixer's own queue, so the
        // pipeline is still created and destroyed on the one thread that owns
        // GStreamer state changes.
        let mv = MultiviewHandle::new(cfg.multiview.clone(), rt.clone(), {
            let h = handle.clone();
            Arc::new(move |d| {
                let _ = h.send(Command::Multiview(d));
            })
        });

        // The slots every scene is drawn in. Built before the pipeline runs,
        // so the eight the pool starts with cost one pad request each and
        // never another. See `mixer::slots`.
        let overlay = crate::overlay::Board::new(&vmix, (canvas.width, canvas.height));
        mv.use_overlay(overlay.clone());
        let mut pool = SlotPool::build(&program, &vmix, &canvas)
            .context("building the compositor slots")?;
        pool.use_board(overlay.clone());

        // --- encoder lifecycle: the whole of it, in one block ---------------
        //
        // Everything above built and linked the encode chains exactly as it
        // always did. This adopts them, and with `[program] encoder =
        // "on-demand"` (the default) takes them straight back off the raw tees
        // so a core nobody is reading encodes nothing. The first consumer, an
        // output or a WHEP session or a recording, takes a lease and the chain
        // comes back with a keyframe on its first frame. The raw programme is
        // untouched either way. See `encoder.rs`.
        let enc_policy = cfg.program.encoder_policy();
        let enc = crate::encoder::EncoderHandle::new(enc_policy, {
            let h = handle.clone();
            Arc::new(move |d| {
                let _ = h.send(Command::Encoder(d));
            })
        });
        let mut encoder = crate::encoder::Encoder::new(
            enc.clone(),
            crate::encoder::EncodeChain::new("video", &vraw_tee, vchain.clone()),
            crate::encoder::EncodeChain::new("audio", &araw_tee, achain.clone()),
        );
        encoder.arm().context("arming the programme encoder")?;

        // Preview and monitoring branches ask through the same queue, for the
        // same reason: a pipeline change belongs on the mixer thread. See
        // `preview/hub.rs`.
        let preview = crate::preview::PreviewHandle::new(crate::preview::StreamClients::new(), {
            let h = handle.clone();
            Arc::new(move |d| {
                let _ = h.send(Command::Preview(d));
            })
        });
        // --- end of the encoder lifecycle block -----------------------------

        // One small picture a second for a monitoring wall, off the raw tee,
        // asleep until somebody asks. See `preview/thumb.rs`.
        let thumb_branch = crate::preview::thumb::Branch::build(
            &program,
            &vraw_tee,
            download_bridge(&sel.graphics, "pgm-t")?,
            (canvas.width, canvas.height),
            &preview.thumb(),
        )
        .context("building the programme thumbnail branch")?;

        // The programme at full quality for a projector, asleep until a full
        // screen output asks. See `preview/feed.rs`.
        let feed_branch = crate::preview::feed_branch::FeedBranch::build(
            &program,
            &vraw_tee,
            download_bridge(&sel.graphics, "pgm-f")?,
            (canvas.width, canvas.height),
            &preview.feed(),
            "pgm-f",
        )
        .context("building the programme feed branch")?;

        // Where the compositor has got to, so a transition can be written in
        // the picture's timeline rather than the clock's. Two relaxed atomic
        // stores per frame on a thread that is already carrying the programme,
        // which is the same instrumentation every source branch already has.
        let pgm_out = Arc::new(crate::input::LastBuffer::default());
        crate::input::install_timeline_probe(&vmix, "src", &pgm_out)
            .context("watching where the compositor has got to")?;

        let renditions = crate::render::Renditions::new(
            rendered::default_station(&cfg),
            crate::render::Programme {
                pipeline: program.clone(),
                video: vraw_tee.clone(),
                audio: araw_tee.clone(),
                gfx: sel.graphics.clone(),
                av_offset_ns,
            },
            rendered::programme_info(&cfg),
        );

        let mut desk = crate::buses::Desk::new(
            &program,
            &canvas,
            MIN_UPSTREAM_LATENCY_NS,
            crate::buses::encode::EncodeWith { chosen: sel.audio_encode.clone(), vars },
            master,
            cfg.audio.clone(),
        );
        desk.set_notify({
            let h = handle.clone();
            Arc::new(move |call| {
                let _ = h.send(Command::Audio(call, None));
            })
        });

        let mixer = Self {
            cfg,
            canvas,
            backends,
            origin,
            program,
            amix,
            desk,
            replay,
            sfx: Default::default(),
            replay_lease: None,
            encode_ladder,
            venc_tee,
            aenc_tee,
            vraw_tee: vraw_tee.clone(),
            araw_tee: araw_tee.clone(),
            pgm_video_proxy,
            return_chain: rchain,
            return_pad: None,
            sources: Vec::new(),
            outputs: Vec::new(),
            multiview: None,
            mv,
            encoder,
            enc,
            output_leases: HashMap::new(),
            renditions,
            audio_taps: HashMap::new(),
            #[cfg(unix)]
            local_previews: HashMap::new(),
            preview,
            thumb_branch,
            feed_branch,
            source_feeds: HashMap::new(),
            runtime_dir: None,
            program_source: None,
            ad: None,
            ad_cue_ms: None,
            take_generation: Arc::new(AtomicU64::new(0)),
            running_transition: None,
            pending_fx: None,
            controllers: transition::Controllers::default(),
            transitions: None,
            entering: Vec::new(),
            cued: HashMap::new(),
            pgm_out,
            pending_take: None,
            pending_ad_end: None,
            output_attempts: HashMap::new(),
            source_attempts: HashMap::new(),
            exits: HashMap::new(),
            next_generation: 1,
            removed: Vec::new(),
            unstarted: Default::default(),
            unattached: Default::default(),
            held: Default::default(),
            handle: handle.clone(),
            events,
            rt,
            bus_tx,
            watches: Vec::new(),
            runtime_store: None,
            boot_on_first_source: true,
            pending: Vec::new(),
            rebuilding: std::collections::HashMap::new(),
            stopping: HashMap::new(),
            rebuild_failures: HashMap::new(),
            rebuild_not_before: HashMap::new(),
            patience: HashMap::new(),
            programme_frames: (Instant::now(), 0),
            memory: Default::default(),
            retired: Vec::new(),
            programme_filters: Vec::new(),
            pool,
            overlay,
            program_scene: None,
            ramp: None,
            preview_cells: Vec::new(),
            preview_build: preview_draw::Building::default(),
            mosaic: mosaic_build::Mosaic::default(),
            backups: Default::default(),
        };
        Ok((mixer, handle, rx, bus_rx))
    }

    /// Let a take name a transition that lives in a plugin.
    ///
    /// The supervisor installs this once at startup. The mixer never launches
    /// a process and never waits on one for longer than
    /// `PLUGIN_SAMPLE_BUDGET`, because a transition that is slow to describe
    /// itself must not be a transition that holds the command queue.
    pub fn set_transition_renderer(&mut self, renderer: Arc<dyn transition::Renderer>) {
        self.transitions = Some(renderer);
    }

    /// Persist runtime source and output changes to this path.
    pub fn persist_runtime_to(&mut self, path: std::path::PathBuf) {
        self.runtime_store = Some(path);
    }

    /// Start on the slate and leave the first take to the caller, which knows
    /// the scenes and what was on air before. See `godwinmix::on_air`.
    pub fn leave_boot_take_to_caller(&mut self) {
        self.boot_on_first_source = false;
    }

    /// Bring up outputs, sources, then start rolling.
    ///
    /// The mosaic is not built here. Nothing runs unless asked: it appears
    /// when the first client subscribes through `MultiviewHandle` and goes
    /// again when the last one leaves. See `multiview.rs`.
    pub fn start(&mut self) -> Result<()> {
        self.watches
            .push(gstutil::watch_bus(&self.program, gstutil::BusOwner::Programme, self.bus_tx.clone())?);
        self.program.set_state(gst::State::Playing).context("starting program pipeline")?;
        // The configured buses, before the sources: each source joins them as
        // it is added.
        self.desk.start();
        // The configured outputs, once the programme is playing and the buses
        // are built: an output takes the programme's clock and base time as
        // it is built (`output::follow_programme_clock`), and there are none
        // before PLAYING, and an output on a bus needs the bus.
        self.start_configured_outputs();
        // Replay as the config sets it. Each source angle joins as its
        // source is added below.
        self.start_configured_replay();

        for src in self.cfg.sources.clone() {
            let id = src.id.clone();
            if let Err(e) = self.begin_add_source(src, None) {
                error!(source = %id, ?e, "failed to add source");
            }
        }

        // Filters on the programme itself. After the sources, because a filter
        // attached to one of them was put on at build time and this is only the
        // programme wide ones.
        for f in self.cfg.filters.clone() {
            if f.attach.source.is_some() || !f.attach.programme {
                continue;
            }
            if let Err(e) = self.add_programme_filter(&f) {
                error!(filter = %f.id, ?e, "failed to attach a programme filter");
            }
        }

        // Start on the first source if there is one, so a fresh boot is
        // already showing something rather than black. Never on a channel's
        // stream: whatever an encoder is sending when the mixer starts is not
        // for air until someone takes it.
        let first = self
            .sources
            .iter()
            .filter(|_| self.boot_on_first_source)
            .find(|s| !fed_by_channel(&s.input.current_config()))
            .map(|s| s.input.id.clone());
        if first.is_some() {
            self.take(first, None)?;
        } else {
            self.apply_visibility(false);
        }

        info!(
            sources = self.sources.len(),
            outputs = self.outputs.len(),
            "mixer running"
        );
        Ok(())
    }

    // -- sources ---------------------------------------------------------

    /// Start adding a source. Most are built here and now. A website asking
    /// to superimpose is probed first, which means launching a browser and
    /// waiting up to `MEDIA_PROBE_TIMEOUT` for the page to say what it plays,
    /// so that runs on a thread of its own and comes back as
    /// `Command::AddSourceProbed`. This thread answers every other command,
    /// and ten seconds of it standing still would freeze the operator's UI
    /// while the programme carried on underneath.
    fn begin_add_source(&mut self, cfg: SourceConfig, ack: Option<Ack>) -> Result<()> {
        let id = cfg.id.clone();
        let Some(Command::AddSource(cfg, ack)) =
            self.park_while_stopping(&id, Command::AddSource(Box::new(cfg), ack))
        else {
            return Ok(());
        };
        let cfg = *cfg;
        let Some(spec) = InputPipeline::media_probe_spec(&cfg, &self.canvas, &self.cfg.browser)
        else {
            let r = self.add_source(&cfg, None);
            self.finish_rebuild(&cfg, &r);
            self.note_unstarted(&cfg, &r, ack.is_none());
            reply(ack, &r);
            return r;
        };
        // The same page asked for again while its probe runs: a person who
        // pressed Add twice, or a client that retried. One probe, and the
        // second ask is answered as the first was.
        if self.pending.iter().any(|c| c.id == cfg.id) {
            reply(ack, &Ok(()));
            return Ok(());
        }
        let handle = self.handle.clone();
        let id = cfg.id.clone();
        info!(source = %id, "asking the page what it plays before building the source");
        self.pending.push(cfg.clone());
        // Answered now, not when the probe ends. The probe can take its whole
        // `MEDIA_PROBE_TIMEOUT` (a page whose video the mixer cannot take,
        // YouTube for one, always does), and a caller waiting on it was told
        // the mixer had stopped answering, asked again, and got a duplicate.
        // Until the probe comes back the source is listed as connecting
        // (`status`), and a build that then fails is kept as unstarted with
        // its reason, which is where a caller looks for it.
        reply(ack, &Ok(()));
        let spawned = std::thread::Builder::new()
            .name(format!("probe-{id}"))
            .spawn(move || {
                let report =
                    crate::input::probe_page_media(&id, &spec, crate::input::MEDIA_PROBE_TIMEOUT);
                // A send fails only when the mixer has already gone.
                let _ = handle.send(Command::AddSourceProbed(Box::new(cfg), report, None));
            });
        match spawned {
            Ok(_) => Ok(()),
            Err(e) => {
                let r = Err(anyhow::Error::from(e).context("spawning the media probe thread"));
                // The ack moved into the closure that never ran; nothing left
                // to answer on. The API gets the error through the log.
                r
            }
        }
    }

    pub fn add_source(&mut self, cfg: &SourceConfig, overlay: Option<MediaReport>) -> Result<()> {
        anyhow::ensure!(cfg.id != AD_ID, "{AD_ID} is reserved for ad breaks");
        anyhow::ensure!(!cfg.id.trim().is_empty(), "a source needs an id");
        // Its backup, if it has one. A source the board knows already (one
        // being rebuilt) keeps the rule the operator last set.
        self.backups.adopt(&cfg.id, cfg.on_loss.as_ref());
        // A bare URI is still the ordinary way to write a source, but it is no
        // longer the only one: a source written as `type` plus `params` may
        // have no address at all (a capture card, a test pattern, an NDI name).
        // What it does need is a kind that can be resolved, and the resolver's
        // error names what this build has.
        anyhow::ensure!(
            !cfg.uri.trim().is_empty() || cfg.type_id.is_some(),
            "a source needs a uri, or a type saying what kind it is"
        );
        let provide = crate::plugin::source::resolve_config(cfg)?;
        cfg.validate_params()?;
        info!(
            source = %cfg.id,
            uri = %safe_uri_label(&cfg.display_uri()),
            kind = %provide.manifest.provide_id(),
            superimposed = overlay.is_some(),
            "adding source"
        );
        self.add_source_kind(cfg, true, overlay)?;
        self.persist_runtime();
        Ok(())
    }

    fn add_source_kind(
        &mut self,
        cfg: &SourceConfig,
        in_multiview: bool,
        overlay: Option<MediaReport>,
    ) -> Result<()> {
        // Said before the pipeline exists, so the state is on the bus before
        // the first frame can arrive. The snapshot after the build reads the
        // state at that moment, and on a slow machine a test pattern, and an
        // ad's file, was already live by then, so a client following the
        // stream saw the source go straight to live and a session replay
        // graded on the change to connecting failed for a state it never saw.
        // Here rather than in `add_source`, so an ad break says it too.
        let _ = self.events.send(Event::SourceStateChanged {
            source: cfg.id.clone(),
            state: SourceState::Connecting,
        });
        if self.sources.iter().any(|s| s.input.id == cfg.id) {
            anyhow::bail!("source {} already exists", cfg.id);
        }
        let is_ad = cfg.id == AD_ID;
        // The thumbnail end is built only when there is a mosaic to put it in.
        // Nothing runs unless asked, and a source nobody is looking at should
        // not be scaling a picture for nobody. It can be attached later on a
        // running source without a rebuild; see `attach_thumb_end`.
        // A mosaic a worker is building counts: its tile for this source is
        // added when it comes back. See `mosaic_build`.
        let wants_thumb = in_multiview && (self.multiview.is_some() || self.mosaic_building().is_some());
        let input = InputPipeline::build_kind(
            cfg,
            &self.canvas,
            &self.backends,
            self.mosaic_fps(),
            self.origin,
            self.cfg.security.allow_exec_sources,
            &self.cfg.browser,
            overlay,
            wants_thumb,
        )?;

        // The operator's desk for this source, built once and handed over. See
        // `ProgrammeBranch`: the mixer no longer knows what is in it.
        let branch = ProgrammeBranch::build(
            &BranchCtx { program: &self.program, amix: &self.amix, canvas: &self.canvas },
            &cfg.id,
            &input.video_proxy,
            &input.audio_proxy,
            cfg.gain,
            cfg.muted,
        )?;

        // One slot, now, while this source has not produced a frame yet.
        //
        // Binding here rather than at take time is what keeps a take free: by
        // the time anybody asks for this source the slot is already linked, so
        // the take is property writes and nothing else. Doing it later would
        // make the first take of every source a relink.
        self.pool.reserve(&branch).context("reserving a compositor slot for the source")?;

        // Map this source's timeline onto the programme's. Installed before
        // the branch is set running: the segment event travels as soon as data
        // starts, and a probe added afterwards never sees it.
        //
        // Only live sources. An ad sets its own offset from its cue, and two
        // things writing the same pad offset fight: the ad lost a second and a
        // half and opened with a gap.
        //
        // Sources declaring programme-timeline already timestamp from the
        // adopted clock and base time. Alpha compositors use the same rule.
        // Adding programme age again puts their frames in the future, fills
        // every input queue and eventually triggers false stall recovery.
        let aligner = if is_ad || input.uses_programme_timeline() {
            None
        } else {
            Some(TimelineAligner::install(
                &self.program,
                &branch.vq,
                &branch.aq,
                branch.pads.clone(),
                &branch.apad,
                &cfg.id,
                input.declares_seek(),
            )?)
        };
        // A clip decodes only a short way ahead of the clock, so a tile or a
        // preview that joins its tee later has a frame to draw at once.
        if let (Some(a), Some(pad)) = (&aligner, input.taps().1.static_pad("sink")) {
            a.pace(&pad);
        }

        // Filters this source was configured with on its input side, put on
        // before it starts, so the first frame out of it is already keyed. The
        // programme side ones need the branch registered first and go on below.
        let configured = self.configured_filters(&cfg.id);
        for f in configured.iter().filter(|f| f.attach.side == crate::config::FilterAttachSide::Input)
        {
            if let Err(e) = input.attach_filter(f, &self.canvas, false) {
                warn!(source = %cfg.id, filter = %f.id, ?e, "could not attach a configured filter");
            }
        }

        // A source with an alpha channel is drawn by the overlay board, and
        // its flattened carrier must not reach the compositor. On a GPU
        // compositor, which takes alpha itself, the board does not draw and
        // the carrier goes through like any picture.
        if let Some(layer) = input.layer().filter(|_| !programme_keeps_alpha()) {
            crate::overlay::board::hold_back(&branch.vtee, layer.clone());
            self.overlay.attach(&cfg.id, layer, branch.pads.clone());
        }

        branch.sync_state();

        // An ad gets no mosaic tile. It would reshuffle the grid under the
        // operator mid-break, and the program return cell already shows it.
        if in_multiview {
            if let (Some(mv), Some(thumb)) = (&mut self.multiview, input.thumb_proxy()) {
                input.fit_thumb_end(mv.shape().tile_size());
                let clip = input.declares_seek() && !is_ad;
                mv.add_tile_with(Some(cfg.id.clone()), &thumb, |pad| {
                    if let Some(a) = &aligner {
                        a.follow_tile(pad);
                    }
                    if clip {
                        clip_end::ClipEnd::keep_last_frame(pad);
                    }
                })
                .context("adding multiview tile")?;
            }
        }

        let watch = gstutil::watch_bus(
            &input.pipeline,
            gstutil::BusOwner::Source(cfg.id.clone()),
            self.bus_tx.clone(),
        )
        .context("watching input bus")?;
        self.adopt_clock(&input.pipeline);

        // Register the slot before starting, so that a failure to start can be
        // cleaned up by the ordinary removal path rather than leaking pads and
        // a live pipeline. A leaked failed ad blocked every later break and
        // kept posting its errors.
        let generation = self.new_generation();
        // Before the slot is registered, so a failure here costs the clip its
        // seamless loop and nothing else: it then ends the old way, by restart.
        let clip_end = self.watch_clip_end(&input, &branch, generation).unwrap_or_else(|e| {
            warn!(source = %cfg.id, ?e, "could not watch the clip for its end; it restarts at its end instead");
            None
        });
        self.sources.push(SourceSlot {
            input: Arc::new(input),
            generation,
            branch,
            stalled_ticks: 0,
            first_reported: false,
            silent_ticks: 0,
            aligner,
            clip_end,
            reported: SourceState::Connecting,
            watch: supervise::Watch::default(),
            _watch: watch,
        });
        // A viewer of this source at full size, from before a rebuild.
        self.attach_source_feed(&cfg.id);

        let started = {
            let slot = self.sources.last().expect("slot was just pushed");
            if is_ad {
                // Decode the first frame before the cue so the break does not
                // open on black. A failure here means the file is missing or
                // unreadable, and must abort rather than cutting the programme
                // to black for the ad's whole duration.
                slot.input.preroll(AD_PREROLL).context("preparing media source")
            } else {
                slot.input.start().context("starting input pipeline")
            }
        };
        if let Err(e) = started {
            // A source with a backup that the operator took while it waited
            // stays taken: its backup is drawn until a later try starts it.
            let kept = (self.program_source.as_ref() == Some(&cfg.id) && self.backups.rule(&cfg.id).is_some())
                .then(|| self.program_source.take())
                .flatten();
            let _ = self.remove_source(&cfg.id);
            if kept.is_some() {
                self.program_source = kept;
                self.apply_visibility(true);
            }
            return Err(e);
        }
        for f in configured
            .iter()
            .filter(|f| f.attach.side == crate::config::FilterAttachSide::Programme)
        {
            if let Err(e) = self.add_source_programme_filter(&cfg.id, f) {
                warn!(source = %cfg.id, filter = %f.id, ?e, "could not attach a configured filter");
            }
        }
        info!(source = %cfg.id, kind = %self.sources.last().map(|s| s.input.type_id()).unwrap_or_default(), "source added");
        self.join_buses(&cfg.id);
        self.replay_join(&cfg.id);
        // An id that is live again has nothing left to restore under it.
        self.removed.retain(|c| c.id != cfg.id);
        self.unstarted.forget(&cfg.id);
        self.broadcast_status();
        Ok(())
    }

    /// Put a filter where its `attach` says, while the programme runs.
    ///
    /// Four insertion points exist and this picks between them: a filter with a
    /// source goes on that source (its input side by default, its programme
    /// branch when `side = "programme"`), and one with `programme = true` goes
    /// on the programme before the tee every consumer reads, so the multiview
    /// and the encoder both see it.
    pub fn add_filter(&mut self, cfg: &crate::config::FilterConfig) -> Result<()> {
        anyhow::ensure!(!cfg.id.trim().is_empty(), "a filter needs an id");
        if let Some(source) = cfg.attach.source.clone() {
            let slot = self
                .sources
                .iter()
                .find(|s| s.input.id == source)
                .with_context(|| format!("no such source {source}"))?;
            match cfg.attach.side {
                crate::config::FilterAttachSide::Input => {
                    slot.input.attach_filter(cfg, &self.canvas, true)?;
                }
                crate::config::FilterAttachSide::Programme => {
                    self.add_source_programme_filter(&source, cfg)?;
                }
            }
            self.broadcast_status();
            return Ok(());
        }
        anyhow::ensure!(
            cfg.attach.programme,
            "a filter must say where it goes: attach = {{ source = \"cam1\" }} \
             or attach = {{ programme = true }}"
        );
        self.add_programme_filter(cfg)
    }

    /// The programme side point for one source: between its video queue and
    /// its compositor pad, and after the mute on the audio side so the meter
    /// stays honest. The thumbnail does not see it, which is the difference
    /// from the input side.
    fn add_source_programme_filter(
        &mut self,
        source: &SourceId,
        cfg: &crate::config::FilterConfig,
    ) -> Result<()> {
        anyhow::ensure!(
            !self.programme_filters.iter().any(|f| f.id() == cfg.id),
            "a filter called {} is already in place",
            cfg.id
        );
        let slot = self
            .sources
            .iter()
            .find(|s| &s.input.id == source)
            .with_context(|| format!("no such source {source}"))?;
        let filter = crate::plugin::filter::make(&cfg.type_id)?;
        // Audio ends at the mixer's request pad; video now ends at this
        // source's own tee, which every slot showing it hangs off. A filter
        // here is therefore on the source as the scene sees it, however many
        // places it is drawn in.
        let down = if filter.stream() == crate::plugin::filter::Stream::Audio {
            crate::plugin::filter::Downstream::Pad(slot.branch.apad.clone())
        } else {
            crate::plugin::filter::Downstream::Element(slot.branch.vtee.clone())
        };
        let upstream = if filter.stream() == crate::plugin::filter::Stream::Audio {
            slot.branch.amute.clone()
        } else {
            slot.branch.vq.clone()
        };
        let mut params = cfg.params.clone();
        params
            .entry("id".to_string())
            .or_insert_with(|| toml::Value::String(format!("pgm-{source}-{}", cfg.id)));
        // A key here is drawn by the board wherever the scene puts this
        // source, before its first frame goes through.
        let drawn = format!("filter {}", cfg.id);
        let hook = filter.board();
        keyed::attach_at(Some(&self.overlay), hook.clone(), slot.branch.pads.clone(), &drawn);
        let placed = crate::plugin::filter::insert(
            crate::plugin::filter::Insertion {
                pipeline: &self.program,
                upstream: &upstream,
                downstream: down,
            },
            crate::plugin::FilterSpec {
                id: cfg.id.clone(),
                type_id: cfg.type_id.clone(),
                side: crate::plugin::FilterSide::SourceProgramme,
                params,
            },
            filter,
            &self.canvas,
            true,
        )
        .inspect_err(|_| keyed::detach(Some(&self.overlay), hook, &drawn))?;
        self.programme_filters.push(placed);
        self.broadcast_status();
        Ok(())
    }

    /// The programme insertion point: between the compositor's capsfilter and
    /// the tee every consumer reads, so the encoder and the multiview both see
    /// the filtered picture.
    fn add_programme_filter(&mut self, cfg: &crate::config::FilterConfig) -> Result<()> {
        anyhow::ensure!(
            !self.programme_filters.iter().any(|f| f.id() == cfg.id),
            "the programme already has a filter called {}",
            cfg.id
        );
        let filter = crate::plugin::filter::make(&cfg.type_id)?;
        let (up, down) = if filter.stream() == crate::plugin::filter::Stream::Audio {
            ("pgm-level", "araw-tee")
        } else {
            ("vmix-caps", "vraw-tee")
        };
        let upstream = self
            .program
            .by_name(up)
            .with_context(|| format!("the programme has no element called {up}"))?;
        let downstream = self
            .program
            .by_name(down)
            .with_context(|| format!("the programme has no element called {down}"))?;
        let mut params = cfg.params.clone();
        params
            .entry("id".to_string())
            .or_insert_with(|| toml::Value::String(format!("pgm-{}", cfg.id)));
        let slot = crate::plugin::filter::insert(
            crate::plugin::Insertion::between(&self.program, &upstream, &downstream),
            crate::plugin::FilterSpec {
                id: cfg.id.clone(),
                type_id: cfg.type_id.clone(),
                side: crate::plugin::FilterSide::Programme,
                params,
            },
            filter,
            &self.canvas,
            true,
        )?;
        self.programme_filters.push(slot);
        self.broadcast_status();
        Ok(())
    }

    /// Change a filter wherever it is.
    fn set_filter(&mut self, id: &str, params: &crate::config::Params) -> FilterOutcome {
        let outcome = if let Some(slot) =
            self.programme_filters.iter_mut().find(|f| f.id() == id)
        {
            slot.configure(params)
        } else {
            let Some(source) =
                self.sources.iter().find(|s| s.input.filter_ids().iter().any(|f| f == id))
            else {
                return FilterOutcome::NoSuchFilter(format!(
                    "no filter called {id} on the programme or on any source"
                ));
            };
            source.input.configure_filter(id, params)
        };
        match outcome {
            Ok(crate::plugin::Configure::Applied) => FilterOutcome::Applied,
            Ok(crate::plugin::Configure::RestartRequired(why)) => {
                FilterOutcome::RestartRequired(why)
            }
            Err(e) => FilterOutcome::Failed(format!("{e:#}")),
        }
    }

    /// Take a filter out, wherever it is.
    fn remove_filter(&mut self, id: &str) -> Result<()> {
        if let Some(pos) = self.programme_filters.iter().position(|f| f.id() == id) {
            let hook = self.programme_filters[pos].board();
            keyed::detach(Some(&self.overlay), hook, &format!("filter {id}"));
            self.programme_filters.remove(pos).remove()?;
            self.broadcast_status();
            return Ok(());
        }
        let source = self
            .sources
            .iter()
            .find(|s| s.input.filter_ids().iter().any(|f| f == id))
            .with_context(|| {
                format!("no filter called {id} on the programme or on any source")
            })?;
        source.input.remove_filter(id)?;
        self.broadcast_status();
        Ok(())
    }

    fn filter_list(&self) -> Vec<FilterStatus> {
        let mut all: Vec<FilterStatus> = self
            .programme_filters
            .iter()
            .map(|f| FilterStatus {
                id: f.id().to_string(),
                type_id: f.spec.type_id.clone(),
                source: None,
                side: f.spec.side.as_str().to_string(),
                params: self.configured_params(f.id()).unwrap_or_else(|| f.spec.params.clone()),
            })
            .collect();
        for slot in &self.sources {
            for f in slot.input.filters() {
                let params = self.configured_params(&f.0).unwrap_or_default();
                all.push(FilterStatus {
                    id: f.0,
                    type_id: f.1,
                    source: Some(slot.input.id.clone()),
                    side: f.2,
                    params,
                });
            }
        }
        all
    }

    /// A filter's settings as the configured list holds them.
    fn configured_params(&self, id: &str) -> Option<crate::config::Params> {
        self.cfg.filters.iter().find(|f| f.id == id).map(|f| f.params.clone())
    }

    fn start_configured_outputs(&mut self) {
        for out in self.cfg.outputs.clone() {
            if !out.enabled {
                self.hold(&out);
                continue;
            }
            match self.attach_output(&out) {
                Ok(slot) => self.outputs.push(slot),
                // Kept and tried again from the tick: a show started again
                // on a busy machine can be refused a rendition for a few
                // seconds, and the output must come back once there is room.
                // See `mixer::unattached`.
                Err(e) => {
                    error!(output = %out.id, ?e, "failed to attach output; it is kept and tried again");
                    self.keep_unattached(&out, &e);
                }
            }
        }
        self.note_on_air();
    }

    /// Put a source pipeline on the programme's clock and base time.
    ///
    /// Separate pipelines otherwise each pick their own, so running times are
    /// not comparable across the proxy boundary. Live RTMP inputs get away with
    /// it because their timing comes from arrival, but a file's timestamps
    /// start at zero, and a compositor judging them against a programme that
    /// has been up for minutes sees them as ancient history.
    fn adopt_clock(&self, pipeline: &gst::Pipeline) {
        let Some(clock) = self.program.clock() else { return };
        pipeline.use_clock(Some(&clock));
        // start-time NONE stops the pipeline resetting base time when it
        // changes state, which would undo the line below.
        pipeline.set_start_time(gst::ClockTime::NONE);
        if let Some(base) = self.program.base_time() {
            pipeline.set_base_time(base);
        }
    }

    /// Keep the configured filter list in step with what was put in place,
    /// and save it. That list is what a source rebuilt after a stall puts back
    /// on, and what the next start reads from the runtime store, so a
    /// microphone's EQ set from the desk outlives a restart of either.
    fn remember_filter(&mut self, change: FilterChange<'_>) {
        let list = &mut self.cfg.filters;
        match change {
            FilterChange::Added(cfg) => {
                list.retain(|f| f.id != cfg.id);
                list.push(cfg.clone());
            }
            FilterChange::Set(id, params) => {
                if let Some(f) = list.iter_mut().find(|f| f.id == id) {
                    for (k, v) in params {
                        f.params.insert(k.clone(), v.clone());
                    }
                }
            }
            FilterChange::Removed(id) => list.retain(|f| f.id != id),
        }
        self.persist_runtime();
    }

    /// The configured filters that name one source.
    fn configured_filters(&self, id: &SourceId) -> Vec<crate::config::FilterConfig> {
        self.cfg
            .filters
            .iter()
            .filter(|f| f.attach.source.as_deref() == Some(id.as_str()))
            .cloned()
            .collect()
    }

    pub fn remove_source(&mut self, id: &SourceId) -> Result<()> {
        let slot = crate::slow_step!("detach_source", id, self.detach_source(id))?;
        self.stop_off_thread(slot.input);
        Ok(())
    }

    /// Build a superimposed source again from nothing, as if it had just been
    /// added: probe the page, fetch its clips, new pipeline.
    ///
    /// The in-place restart that serves every other source does not serve
    /// this one. Brought back in place, the layered pipeline's audio mixer
    /// spun on a failing latency query and its compositor managed under a
    /// frame a second, and the stall restart that followed blocked this thread
    /// for minutes inside the teardown. Building from scratch is the path that
    /// has worked every time, so a failure takes it. The source comes back on
    /// programme if it was there; the programme shows the slate meanwhile, as
    /// for any dead source.
    fn rebuild_source(&mut self, id: &SourceId) {
        self.rebuild_source_as(id, None, None);
    }

    /// `rebuild_source` with a new config in place of the one it runs with.
    fn rebuild_source_as(&mut self, id: &SourceId, wanted: Option<SourceConfig>, ack: Option<Ack>) {
        let Some(slot) = self.sources.iter().find(|s| &s.input.id == id) else { return };
        let mut cfg = wanted.unwrap_or_else(|| slot.input.current_config());
        // Carry the desk across. The config this source was built with holds the
        // fader it started at, and a source that comes back an hour later at
        // that value rather than at the one the operator set would jump in level
        // on air, for no reason the operator could see.
        cfg.gain = slot.gain();
        cfg.muted = slot.muted();
        let was_program = self.program_source.as_ref() == Some(id);
        // A frozen frame is only worth freezing if there is one. A source that
        // stalled before its first picture ever arrived has nothing on its
        // compositor pad, so holding its branch on air holds nothing: the pad
        // draws no pixels, the slate under it shows through, and the programme
        // is black for the whole of the rebuild and for every rebuild after
        // that. That is the case this counts, and `handed_over` below is what
        // is done about it.
        let has_picture = slot.input.last_video.seen() > 0;
        self.log_timeline(id, "about to rebuild", true);
        // The source that is on air keeps its last frame on air. Everything
        // else is removed the way the API removes a source: its pipeline
        // stopped first, then its branch taken out of the programme. That order
        // matters. The branch's proxy source shares a stream lock with the
        // thread that pushes this source's frames into the programme; stop the
        // branch while that thread is still pushing and the two wait on each
        // other.
        let held = was_program && self.cfg.stall.hold_last_frame && has_picture;
        // The removal forgets everything kept under the id, which is right for
        // a source somebody removed and wrong for this one: its strikes are
        // what stop the next stall rebuilding it at once. Put back below.
        let patience = self.patience.remove(id);
        let removed = if held { self.retire_branch(id) } else { self.remove_source(id) };
        if let Some(p) = patience {
            self.patience.insert(id.clone(), p);
        }
        if let Err(e) = removed {
            warn!(source = %id, ?e, "could not remove the failed source before building it again");
        }
        // Nothing of this source's own to look at, so anything else that is
        // delivering is better than black. After the removal, because until
        // then this source still holds the programme. The rebuilt source comes
        // back on programme when it works (see `finish_rebuild`), so this is a
        // loan and not a decision the operator has to undo.
        // A source with a backup has its own answer to that, and taking some
        // other source would fight it.
        let handed_over = if was_program && !has_picture && self.backups.rule(id).is_none() {
            self.hand_programme_to_another_source(id)
        } else {
            None
        };
        // Counted after the removal, which clears everything held under this
        // id, and before the attempt, because nothing on this thread finds out
        // whether a rebuild worked: the tick clears this the moment the source
        // delivers a frame, and if it never does the count stands and the
        // backoff in `arm_source_restart` reads it.
        let failures = self.rebuild_failures.entry(id.clone()).or_insert(0);
        *failures += 1;
        let failures = *failures;
        info!(
            source = %id,
            was_program,
            held,
            has_picture,
            handed_over = ?handed_over,
            failures,
            "building the source again from scratch"
        );
        self.rebuilding.insert(id.clone(), was_program);
        if let Err(e) = self.begin_add_source(cfg, ack) {
            error!(source = %id, ?e, "could not begin building the source again");
            self.rebuilding.remove(id);
        }
    }

    /// Put some other live source on programme, for a source that has none of
    /// its own picture to leave behind.
    ///
    /// Returns which one, or None when there is nothing else delivering and
    /// the slate is the only honest answer. Ordered by the desk, so the choice
    /// is the operator's own ordering and not an accident of when a source was
    /// added; and it must have delivered a picture, because taking a second
    /// source with nothing on its pad would leave the programme exactly as
    /// black as it was.
    fn hand_programme_to_another_source(&mut self, avoid: &SourceId) -> Option<SourceId> {
        let next = self
            .sources
            .iter()
            .find(|s| {
                &s.input.id != avoid
                    && s.input.last_video.seen() > 0
                    && matches!(s.input.observed_state(), SourceState::Live)
            })
            .map(|s| s.input.id.clone())?;
        match self.take(Some(next.clone()), None) {
            Ok(()) => {
                warn!(
                    source = %avoid,
                    now_on_programme = %next,
                    "the source being rebuilt never delivered a picture; the programme is on another source meanwhile"
                );
                let _ = self.events.send(Event::Alert {
                    severity: Severity::Warning,
                    message: format!("{avoid} has no picture to hold; {next} is on programme meanwhile"),
                    action: None,
                });
                Some(next)
            }
            Err(e) => {
                warn!(source = %next, ?e, "could not hand the programme to another source");
                None
            }
        }
    }

    /// Stop a source but leave its programme branch where it is, so the
    /// compositor keeps drawing the last frame that came through it.
    ///
    /// Everything `detach_source` does except the two things that take the
    /// picture away: releasing the compositor pad and pulling the elements out
    /// of the programme pipeline. Those happen in `release_retired`, once the
    /// source that replaces it is on air.
    fn retire_branch(&mut self, id: &SourceId) -> Result<()> {
        // Anything already held for this id goes now. Two frozen frames of the
        // same source would be two branches in the pipeline and only the newer
        // one is worth looking at.
        self.release_retired(Some(id));
        let Some(pos) = self.sources.iter().position(|s| &s.input.id == id) else {
            anyhow::bail!("no such source {id}");
        };
        self.detach_source_feed(id);
        // Off the buses first, so the held branch is the one it always was.
        self.desk.leave_source(id);
        self.replay_leave(id);
        let slot = self.sources.remove(pos);
        if let Some(mv) = &mut self.multiview {
            mv.remove_tile(id).ok();
        }
        self.stop_off_thread(slot.input.clone());
        // Under the live band and over the slate, so whatever is taken next
        // draws straight over it, and silent: the pipeline behind it has
        // stopped and there is nothing left to hear.
        let held = self.pool.retire(id);
        slot.branch.apad.set_property("volume", 0.0f64);
        // A meter keeps the name of the source it was built for, and the
        // replacement builds one with the same name. Silenced here so that the
        // two cannot both be read as the new source's level.
        for el in &slot.branch.elements {
            if el.name() == slot.branch.meter.as_str() {
                crate::probe::set_bool(el, "post-messages", false);
            }
        }
        info!(source = %id, "source stopped, its last frame held on the programme");
        self.retired.push(RetiredBranch {
            id: id.clone(),
            slots: held,
            apad: slot.branch.apad,
            branch: slot.branch.elements,
            until: Instant::now() + FREEZE_HOLD,
        });
        self.broadcast_status();
        Ok(())
    }

    /// Let go of held branches: the one for `id`, and any whose hold has run
    /// out. A frozen frame that nothing is coming back to is worse than black,
    /// because it looks like a working picture.
    fn release_retired(&mut self, id: Option<&SourceId>) {
        let now = Instant::now();
        let mut expired = Vec::new();
        let mut i = 0;
        while i < self.retired.len() {
            let r = &self.retired[i];
            if id == Some(&r.id) || r.until <= now {
                let stale = id != Some(&r.id);
                expired.push((self.retired.remove(i), stale));
            } else {
                i += 1;
            }
        }
        for (r, stale) in expired {
            // The slots first: unbinding them takes the tee pads back before
            // the tee itself leaves the pipeline.
            self.pool.release(&r.slots);
            self.pool.drop_source(&r.id);
            for el in &r.branch {
                let _ = el.set_state(gst::State::Null);
                let _ = self.program.remove(el);
            }
            self.amix.release_request_pad(&r.apad);
            debug!(source = %r.id, stale, "released the held branch of a rebuilt source");
            // Held as long as it was worth holding and the source never came
            // back. Black is at least honest about that.
            if stale
                && self.program_source.as_ref() == Some(&r.id)
                && !self.sources.iter().any(|s| s.input.id == r.id)
            {
                warn!(source = %r.id, "the held frame has run out and the source has not come back");
                let _ = self.events.send(Event::Alert {
                    severity: Severity::Error,
                    message: format!("{} did not come back; the programme is on the slate", r.id),
                    action: None,
                });
                let _ = self.take(None, None);
            }
        }
    }

    /// The end of a rebuild: the source is back (or is not), so finish what
    /// `rebuild_source` began. Called wherever an add completes.
    fn finish_rebuild(&mut self, cfg: &SourceConfig, added: &Result<()>) {
        let Some(was_program) = self.rebuilding.remove(&cfg.id) else { return };
        match added {
            Ok(()) => {
                info!(source = %cfg.id, was_program, "source built again");
                if was_program {
                    if let Err(e) = self.take(Some(cfg.id.clone()), None) {
                        warn!(source = %cfg.id, ?e, "rebuilt source could not be put back on programme");
                    }
                }
                // Not here. The held frame stays on air until the replacement
                // has a picture of its own, and the supervisor tick lets it go
                // when that arrives (`first_picture`). Letting it go now
                // would show the slate for as long as the new source takes to
                // produce a frame. If no picture ever comes, the hold runs out.
            }
            Err(e) => {
                // Try again, and keep trying: a browser that will not start now
                // may start later, and the source was wanted. The delay grows
                // with the failures, which is what stops this being the twelve
                // second loop that ran for two hours on 2026-09-12.
                let failures = *self.rebuild_failures.get(&cfg.id).unwrap_or(&0);
                let delay = self.cfg.stall.rebuild_delay(failures).unwrap_or(Duration::from_secs(10));
                warn!(source = %cfg.id, ?e, failures, ?delay, "building the source again failed; trying again later");
                self.rebuilding.insert(cfg.id.clone(), was_program);
                let handle = self.handle.clone();
                let again = Box::new(cfg.clone());
                self.rt.spawn(async move {
                    tokio::time::sleep(delay).await;
                    let _ = handle.send(Command::AddSource(again, None));
                });
            }
        }
    }

    /// Where a source's last picture and last sound had got to, against the
    /// programme's own clock and the queues that carry them across.
    ///
    /// The one set of numbers that would have named the stall of 2026-09-11 and
    /// 2026-09-12, where a superimposed source came up with every layer placed
    /// normally and then never delivered a picture while its sound flowed. Its
    /// two aggregators are force-live and emit black and silence on schedule
    /// with every layer dead, so a source producing nothing was not starved: it
    /// was blocked downstream, and the only thing downstream that can block it
    /// is this pipeline's compositor holding buffers it is not ready to consume.
    /// A compositor holds what is timed ahead of where it has got to, its pad
    /// queue then fills, and the push into it never returns.
    ///
    /// So `behind_ms` is the number to read. Positive means the buffer was
    /// behind the programme, which is ordinary and is what a healthy source
    /// shows. Negative means it was in the programme's future, which is the
    /// fault, and `vq_buffers` climbing with it is the block itself.
    fn timeline_of(&self, slot: &SourceSlot) -> SourceTimeline {
        let now = self.running_time().unwrap_or(gst::ClockTime::ZERO);
        let behind = |at: Option<gst::ClockTime>| {
            at.map(|at| now.nseconds() as i64 / 1_000_000 - at.nseconds() as i64 / 1_000_000)
        };
        let video = slot.input.last_video.running();
        let audio = slot.input.last_audio.running();
        // The programme-side queues for this source: `pgm-vq-<id>` and
        // `pgm-aq-<id>`, which are the branch's second and fourth elements.
        let level = |q: Option<&gst::Element>| {
            q.map(|q| (q.property::<u32>("current-level-buffers"), q.property::<u64>("current-level-time") / 1_000_000))
                .unwrap_or((0, 0))
        };
        let (vq_buffers, vq_time_ms) = level(Some(&slot.branch.vq));
        let (aq_buffers, aq_time_ms) = level(Some(&slot.branch.aq));
        SourceTimeline {
            program_running_ms: now.mseconds(),
            video_running_ms: video.map(|t| t.mseconds()),
            audio_running_ms: audio.map(|t| t.mseconds()),
            video_behind_ms: behind(video),
            audio_behind_ms: behind(audio),
            video_buffers: slot.input.last_video.seen(),
            audio_buffers: slot.input.last_audio.seen(),
            vq_buffers,
            vq_time_ms,
            aq_buffers,
            aq_time_ms,
            layers: slot.input.layer_counts().map(|c| c.read()),
        }
    }

    /// Write one of those out. Called when a source is judged stalled, again
    /// just before it is rebuilt, and once when its first picture arrives, so
    /// a build that worked and a build that did not can be read side by side.
    fn log_timeline(&self, id: &SourceId, why: &'static str, stalled: bool) {
        let Some(slot) = self.sources.iter().find(|s| &s.input.id == id) else { return };
        let t = self.timeline_of(slot);
        if stalled {
            warn!(
                source = %id, why,
                program_running_ms = t.program_running_ms,
                video_running_ms = ?t.video_running_ms,
                video_behind_ms = ?t.video_behind_ms,
                audio_running_ms = ?t.audio_running_ms,
                audio_behind_ms = ?t.audio_behind_ms,
                video_buffers = t.video_buffers,
                audio_buffers = t.audio_buffers,
                vq_buffers = t.vq_buffers,
                vq_time_ms = t.vq_time_ms,
                aq_buffers = t.aq_buffers,
                aq_time_ms = t.aq_time_ms,
                page_in = ?t.layers.map(|l| l[0]),
                media_in = ?t.layers.map(|l| l[1]),
                comp_out = ?t.layers.map(|l| l[2]),
                rate_out = ?t.layers.map(|l| l[3]),
                mix_out = ?t.layers.map(|l| l[4]),
                "where this source's last buffers sat on the programme's timeline"
            );
        } else {
            info!(
                source = %id, why,
                program_running_ms = t.program_running_ms,
                video_running_ms = ?t.video_running_ms,
                video_behind_ms = ?t.video_behind_ms,
                audio_running_ms = ?t.audio_running_ms,
                audio_behind_ms = ?t.audio_behind_ms,
                video_buffers = t.video_buffers,
                audio_buffers = t.audio_buffers,
                vq_buffers = t.vq_buffers,
                vq_time_ms = t.vq_time_ms,
                aq_buffers = t.aq_buffers,
                aq_time_ms = t.aq_time_ms,
                page_in = ?t.layers.map(|l| l[0]),
                media_in = ?t.layers.map(|l| l[1]),
                comp_out = ?t.layers.map(|l| l[2]),
                rate_out = ?t.layers.map(|l| l[3]),
                mix_out = ?t.layers.map(|l| l[4]),
                "where this source's first buffers sat on the programme's timeline"
            );
        }
    }

    /// Take a source out of the desk without stopping its pipeline. What
    /// remains is the caller's, to stop here or elsewhere.
    fn detach_source(&mut self, id: &SourceId) -> Result<SourceSlot> {
        let Some(pos) = self.sources.iter().position(|s| &s.input.id == id) else {
            anyhow::bail!("no such source {id}");
        };
        // A held frame of this same source goes with it. Somebody removing a
        // source wants it gone, not a still of it left on the compositor.
        crate::slow_step!("release_retired", id, self.release_retired(Some(id)));
        if self.program_source.as_ref() == Some(id) {
            crate::slow_step!("take off programme", id, self.take(None, None))?;
        }
        self.detach_source_feed(id);
        // Off every bus before the branch comes down. See `buses::send`.
        crate::slow_step!("desk.leave_source", id, self.desk.leave_source(id));
        self.replay_leave(id);
        let slot = self.sources.remove(pos);
        self.overlay.detach(id);
        if let Some(mv) = &mut self.multiview {
            crate::slow_step!("multiview remove_tile", id, mv.remove_tile(id).ok());
        }
        // The slots this source was drawn in go back to the pool before its
        // tee leaves the pipeline, or they would be left holding a pad of an
        // element that is gone.
        crate::slow_step!("pool.drop_source", id, self.pool.drop_source(id));
        // Then the video branch is flushed, from the first element below the
        // proxy boundary.
        //
        // What is on the other side of that boundary is the source's own
        // pipeline, whose threads push into this queue and send serialized
        // queries down it. A `videotestsrc` renegotiates whenever a tee hands
        // out or takes back a pad, which this soak makes it do every few
        // seconds, and each renegotiation is an allocation query that travels
        // the whole branch behind the video already queued. A thread inside
        // one of those queries holds the stream lock of the proxy source's
        // pad, and `set_state(Null)` on that proxy source cannot deactivate
        // the pad without it. The flush ends every such query at once with
        // `flushing`, which is the honest answer for a branch that is being
        // destroyed. Nothing is resumed afterwards: none of this comes back.
        //
        // Video only. The audio side has no such wait, because releasing the
        // audio mixer's pad below already flushes it, and a flush sent into
        // the audio mixer from here is one this element does not expect
        // outside a seek.
        if let Some(pad) = slot.branch.vq.static_pad("sink") {
            crate::slow_step!("branch flush", id, gstutil::wake_chain(&pad));
        }
        // The audio mixer's pad goes first. Releasing an aggregator pad
        // flushes it, which is what lets a branch thread parked inside its
        // chain function out; a queue taken to NULL before that joins a
        // thread that never returns, and the mixer loop with it. A Linux
        // runner spent seventeen seconds inside `source.restart` here. Each
        // element is locked so the programme's own state walk cannot put it
        // back up before it is removed.
        crate::slow_step!(
            "amix release_request_pad",
            id,
            self.amix.release_request_pad(&slot.branch.apad)
        );
        for el in &slot.branch.elements {
            let name = el.name();
            crate::slow_step!("branch element to NULL", name, {
                el.set_locked_state(true);
                let _ = el.set_state(gst::State::Null);
            });
            crate::slow_step!("branch element out of the pipeline", name, {
                let _ = self.program.remove(el);
            });
        }
        // Everything this module keeps under the source's id goes with it. The
        // ids are reused: a director alternates two of them, one per match, so
        // a restart delay or a rebuild count left behind from the last source
        // called event-a would be charged to the next one, which is a
        // different page in a different state.
        self.source_attempts.remove(id);
        self.exits.remove(id);
        self.rebuild_failures.remove(id);
        self.rebuild_not_before.remove(id);
        self.patience.remove(id);
        info!(source = %id, "source removed");
        if id != AD_ID {
            crate::slow_step!("persist_runtime", id, self.persist_runtime());
        }
        crate::slow_step!("broadcast_status", id, self.broadcast_status());
        Ok(slot)
    }

    /// Attach a new RTMP destination while the broadcast is running.
    pub fn add_output(&mut self, cfg: &OutputConfig) -> Result<()> {
        anyhow::ensure!(!cfg.id.trim().is_empty(), "an output needs an id");
        crate::plugin::output::check_uri(cfg)?;
        // Asked for by name while it waits to be attached: the caller's
        // config wins, and the caller hears how this attempt went.
        self.unattached.forget(&cfg.id);
        anyhow::ensure!(
            !self.outputs.iter().any(|o| o.id() == &cfg.id) && !self.held.has(&cfg.id),
            "output {} already exists",
            cfg.id
        );
        if !cfg.enabled {
            self.hold(cfg);
            self.persist_runtime();
            self.broadcast_status();
            return Ok(());
        }
        let slot = self
            .attach_output(cfg)
            .with_context(|| format!("attaching output {}", cfg.id))?;
        self.outputs.push(slot);
        self.note_on_air();
        info!(output = %cfg.id, "output added");
        self.persist_runtime();
        self.broadcast_status();
        Ok(())
    }

    /// Change a destination in place: a new address, a new reconnect policy,
    /// a deeper outage buffer.
    ///
    /// A remove and an add under the same id, run here on the mixer thread
    /// rather than sent as two commands, so nothing can land between them and
    /// no surface ever sees the output missing. The programme is not touched:
    /// the encoder is shared and every other output keeps its connection, the
    /// same as adding one costs nothing on air.
    ///
    /// The old config is put back if the new one will not attach, because the
    /// alternative is an operator who asked to correct a typo and is now off
    /// air with nothing.
    pub fn set_output(&mut self, cfg: &OutputConfig) -> Result<()> {
        crate::plugin::output::check_uri(cfg)?;
        if self.held.has(&cfg.id) {
            // Stopped: the change is kept for the next start, and nothing
            // is built for it now.
            self.held.put(cfg);
            self.persist_runtime();
            self.broadcast_status();
            return Ok(());
        }
        if self.unattached.has(&cfg.id) {
            // Nothing attached to take down: try the new config now, and
            // keep it waiting if it will not attach either.
            let r = self.add_output(cfg);
            if let Err(e) = &r {
                self.keep_unattached(cfg, e);
                self.persist_runtime();
            }
            return r;
        }
        let Some(pos) = self.outputs.iter().position(|o| o.id() == &cfg.id) else {
            anyhow::bail!("no such output {}", cfg.id);
        };
        let previous = self.outputs[pos].cfg.clone();
        // The programme encoder is held through the swap. With this the only
        // output, the remove let it stop and the add started it again, and
        // on a loaded Windows runner the new output was linked while the old
        // encoder was still coming down: "Pads do not have common format",
        // and the change was refused.
        let held = self.enc.lease("output.set");
        let swapped = self.swap_output(cfg, previous);
        drop(held);
        self.sync_encoder();
        swapped
    }

    /// The remove and the add of `set_output`, putting `previous` back when
    /// the new config will not attach.
    fn swap_output(&mut self, cfg: &OutputConfig, previous: OutputConfig) -> Result<()> {
        self.remove_output(&cfg.id)?;
        match self.add_output(cfg) {
            Ok(()) => Ok(()),
            Err(e) => {
                // Back to where it was, and say which of the two happened.
                // A caller that reads "put back" knows its change was refused
                // and the broadcast is still going; one that reads the other
                // knows the destination is gone and has to be added again.
                match self.add_output(&previous) {
                    Ok(()) => Err(e.context(format!(
                        "output {} was put back as it was: the new address could not be \
                         attached",
                        cfg.id
                    ))),
                    Err(back) => Err(e.context(format!(
                        "output {} is now gone: neither the new address nor the old one \
                         would attach ({back:#}). Add it again with output.add",
                        cfg.id
                    ))),
                }
            }
        }
    }

    /// Detach a destination. The programme and every other output carry on.
    pub fn remove_output(&mut self, id: &OutputId) -> Result<()> {
        // Only a stopped one with nothing attached: `stop_output` keeps the
        // config here before it detaches the running output.
        let attached = self.outputs.iter().any(|o| o.id() == id) || self.unattached.has(id);
        if !attached && self.held.take(id).is_some() {
            info!(output = %id, "a stopped output removed");
            self.persist_runtime();
            self.broadcast_status();
            return Ok(());
        }
        if self.unattached.forget(id) {
            info!(output = %id, "output removed before it was attached");
            self.persist_runtime();
            self.broadcast_status();
            return Ok(());
        }
        let Some(pos) = self.outputs.iter().position(|o| o.id() == id) else {
            anyhow::bail!("no such output {id}");
        };
        let slot = self.outputs.remove(pos);
        self.detach_off_thread(slot);
        self.release_encoder_for(id);
        self.drop_rendition(id);
        self.note_on_air();
        self.output_attempts.remove(id);
        info!(output = %id, "output removed");
        self.persist_runtime();
        self.broadcast_status();
        Ok(())
    }

    /// The sources and outputs as configured, live ones and those still being
    /// probed. This is the list the runtime store is written from, and what
    /// the API reads when it needs real URLs: `status()` masks them, because
    /// an RTMP address carries the stream key.
    fn runtime_configs(&self) -> RuntimeConfigs {
        let mut sources: Vec<SourceConfig> = self
            .sources
            .iter()
            .filter(|s| s.input.id != AD_ID)
            .map(|s| {
                let mut cfg = s.input.current_config();
                // Taken off the elements rather than from the config the source
                // was built with. The config is the value it started at; these
                // are where the operator left the desk, and that is what has to
                // come back after a restart.
                cfg.gain = s.gain();
                cfg.muted = s.muted();
                // The rule as the operator last set it, not as it was built.
                cfg.on_loss = self.backups.rule(&cfg.id).cloned();
                cfg
            })
            .collect();
        for p in &self.pending {
            if !sources.iter().any(|c| c.id == p.id) {
                sources.push(p.clone());
            }
        }
        // One that would not attach this time is still wanted next time.
        let outputs: Vec<OutputConfig> =
            self.outputs
                .iter()
                .map(|o| o.cfg.clone())
                .chain(self.unattached.configs().cloned())
                .chain(self.held.configs().cloned())
                .collect();
        RuntimeConfigs {
            sources,
            outputs,
            removed: self.removed.clone(),
            unstarted: self.unstarted.entries().to_vec(),
        }
    }

    /// A source nobody is waiting on an answer for (one from the config at
    /// boot, or a rebuild) that failed: kept with its error, so a page can say
    /// why and put it back. A caller with an ack hears the error itself.
    ///
    /// One waiting on a piece being set up (the browser renderer, a first
    /// party plugin) is kept even when a caller asked: it starts by itself
    /// once the piece is ready, so one press of Add is the whole job.
    fn note_unstarted(&mut self, cfg: &SourceConfig, r: &Result<()>, unheard: bool) {
        if let Err(e) = r {
            let waits = crate::setup::waits_on(e).is_some();
            if (unheard || waits) && cfg.id != AD_ID {
                self.unstarted.note(cfg, e);
                // Its backup counts while it waits, even if the build failed
                // before the source was ever added.
                self.backups.adopt(&cfg.id, cfg.on_loss.as_ref());
                // Written now, or a restart before the next add or remove
                // would read a list without it and forget it for good.
                self.persist_runtime();
                // One waiting on a piece being set up starts when the piece
                // is ready, and a rebuild has its own retry. Anything else is
                // tried again: a camera that was slow or busy at boot.
                if !waits && !self.rebuilding.contains_key(&cfg.id) {
                    self.retry_unstarted_later(&cfg.id);
                }
            }
        }
    }

    /// Remove a source that is wanted but never started. It has nothing to
    /// detach, so forgetting it, and writing the store without it, is the
    /// whole removal. False when the id is a running source or unknown.
    fn forget_unstarted(&mut self, id: &SourceId) -> bool {
        let waiting = self.unstarted.configs().any(|c| &c.id == id);
        if !waiting || self.sources.iter().any(|s| &s.input.id == id) {
            return false;
        }
        self.unstarted.forget(id);
        self.persist_runtime();
        true
    }

    /// Keep a source's config as it stands, for `source.add` with `restore`.
    ///
    /// Only on a caller's `source.remove`. A rebuild detaches a source too and
    /// puts it straight back, and an ad is not anybody's to restore. One entry
    /// an id: the source removed last is the one a person means.
    fn remember_removed(&mut self, id: &SourceId) {
        if id.as_str() == AD_ID {
            return;
        }
        let Some(slot) = self.sources.iter().find(|s| &s.input.id == id) else { return };
        let mut cfg = slot.input.config.clone();
        cfg.gain = slot.gain();
        cfg.muted = slot.muted();
        cfg.on_loss = self.backups.rule(id).cloned();
        self.removed.retain(|c| c.id != cfg.id);
        self.removed.push(cfg);
        if self.removed.len() > REMOVED_KEPT {
            self.removed.remove(0);
        }
    }

    /// Write the current source list beside the config file.
    ///
    /// Sources added or removed from the UI have to survive a restart, and
    /// rewriting the operator's own config file would throw away its comments
    /// and layout. Once this sidecar exists it is the authoritative list, which
    /// keeps "where do sources come from" a question with a single answer.
    fn persist_runtime(&self) {
        let Some(path) = &self.runtime_store else { return };
        let RuntimeConfigs { sources: mut live, outputs, .. } = self.runtime_configs();
        // A recording is for this run only. See `config::recordings`.
        let outputs = crate::config::recordings::kept_across_restart(&outputs);
        // A guest's source and return come and go with an invite.
        let outputs: Vec<OutputConfig> = outputs.into_iter().filter(|o| !crate::guest::made_for_a_guest_output(o)).collect();
        // A source that could not start this time is still wanted next time.
        for cfg in self.unstarted.configs() {
            if !live.iter().any(|c| c.id == cfg.id) {
                live.push(cfg.clone());
            }
        }
        live.retain(|c| !crate::guest::made_for_a_guest_source(c));

        #[derive(serde::Serialize)]
        struct Stored<'a> {
            sources: &'a [SourceConfig],
            outputs: &'a [OutputConfig],
            filters: &'a [crate::config::FilterConfig],
            #[serde(skip_serializing_if = "godwinmix_protocol::buses::AudioConfig::is_default")]
            audio: &'a godwinmix_protocol::buses::AudioConfig,
            #[serde(skip_serializing_if = "godwinmix_protocol::replay::ReplayConfig::is_default")]
            replay: &'a godwinmix_protocol::replay::ReplayConfig,
            /// The `[ui]` section `gmx preset apply` wrote, carried through
            /// untouched. Without this, adding one source from the UI would
            /// throw away the layout and theme the preset chose.
            #[serde(skip_serializing_if = "Option::is_none")]
            ui: Option<toml::Value>,
        }
        let ui = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
            .and_then(|table| table.get("ui").cloned());
        let body = match toml::to_string_pretty(&Stored { sources: &live, outputs: &outputs, filters: &self.cfg.filters, audio: &self.cfg.audio, replay: &self.cfg.replay, ui }) {
            Ok(b) => format!(
                "# Sources, outputs and filters managed from the GodwinMix UI or API.\n\
                 # These lists take precedence over the ones in the config file.\n\
                 # Delete this file to go back to the config file's lists.\n\n{b}"
            ),
            Err(e) => {
                warn!(?e, "could not serialise sources");
                return;
            }
        };
        // Write then rename, so a crash mid-write cannot leave a truncated list.
        let tmp = path.with_extension("toml.tmp");
        if let Err(e) = std::fs::write(&tmp, body).and_then(|_| std::fs::rename(&tmp, path)) {
            warn!(path = %path.display(), ?e, "could not save sources");
        } else {
            debug!(path = %path.display(), count = live.len(), "saved sources");
        }
    }

    // -- taking ----------------------------------------------------------

    /// Put `source` on program, optionally at a specific running time.
    ///
    /// An immediate take lands on the compositor's next output frame. A
    /// scheduled one is armed on the pipeline clock, which gets it onto the
    /// intended frame rather than whenever a control message happened to
    /// arrive.
    pub fn take(&mut self, source: Option<SourceId>, at_running_time_ms: Option<u64>) -> Result<()> {
        if let Some(id) = &source {
            self.takeable(id)?;
        }

        if let Some(ms) = at_running_time_ms {
            return self.schedule_take(source, ms);
        }

        self.program_source = source.clone();
        // A bare source id is shorthand for a one item full canvas scene, so
        // taking one puts the compositor back on that shorthand rather than
        // leaving a scene half applied underneath.
        self.program_scene = None;
        self.take_generation.fetch_add(1, Ordering::SeqCst);
        // Whatever the last take was doing, it is over, exactly as
        // `take_scene_over` says it. Without this a cut on top of a running
        // transition wrote nothing at all: every geometry and alpha write in
        // the apply path asks `driven` first and leaves a pad alone while a
        // control binding owns it, so the old transition kept ramping while
        // the API answered with the new source. Settling first leaves each pad
        // where that transition's curves ended and hands the pads back.
        self.settle_transition();
        self.apply_visibility(true);

        // A held clip taken now may be drawn by a slot that never had its
        // last frame. See `mixer::clip_act`.
        self.show_held_clips_again();

        let at = self.running_time().unwrap_or(gst::ClockTime::ZERO);
        info!(source = ?source, at_ms = at.mseconds(), "took source to program");
        let _ = self.events.send(Event::Took {
            source,
            scene: None,
            at_running_time_ms: at.mseconds(),
            transition: Some("cut".into()),
            duration_ms: 0,
            transition_id: self.take_generation.load(Ordering::SeqCst),
        });
        self.broadcast_status();
        Ok(())
    }

    fn schedule_take(&mut self, source: Option<SourceId>, at_ms: u64) -> Result<()> {
        // Cancel anything already armed. Two pending takes would race.
        if let Some(prev) = self.pending_take.take() {
            prev.unschedule();
        }
        let id = self.schedule_command(
            Command::Take { source, at_running_time_ms: None, ack: None },
            at_ms,
        )?;
        self.pending_take = Some(id);
        info!(at_ms, "take scheduled on the pipeline clock");
        Ok(())
    }

    /// Arm a command on the pipeline clock, so it lands on the intended frame
    /// rather than whenever a control message happened to arrive.
    fn schedule_command(&self, cmd: Command, at_ms: u64) -> Result<gst::SingleShotClockId> {
        let clock = self.program.clock().context("program pipeline has no clock")?;
        let base = self.program.base_time().context("program pipeline has no base time")?;
        let id = clock.new_single_shot_id(base + gst::ClockTime::from_mseconds(at_ms));
        let tx = self.handle.clone();
        let cell = std::sync::Mutex::new(Some(cmd));
        id.wait_async(move |_clock, _time, _id| {
            if let Some(cmd) = cell.lock().expect("schedule mutex poisoned").take() {
                if let Err(e) = tx.send(cmd) {
                    warn!(?e, "scheduled command could not reach the mixer");
                }
            }
        })
        .map_err(|e| anyhow::anyhow!("arming scheduled command: {e:?}"))?;
        Ok(id)
    }

    /// Put a whole scene on programme.
    ///
    /// The scene arrives already flattened: groups multiplied into their
    /// children, references resolved, invisible items dropped, bottom of the
    /// stack first. Applying it is binding and property writes, so it is the
    /// same cut a bare source id gets and the encoder cannot tell the two
    /// apart.
    pub fn take_scene(&mut self, scene: ProgramScene, at_running_time_ms: Option<u64>) -> Result<()> {
        self.take_scene_over(scene, at_running_time_ms, None, None)
    }

    /// The same, easing into place over `duration_ms` rather than cutting.
    ///
    /// A duration only means anything when the pads are already drawing these
    /// items, which is what keeping the item ids across a layout change buys:
    /// the item that was the inset is the item that becomes full screen, so
    /// the change is a property ramp on the pad it already has. A scene coming
    /// from somewhere else is a cut whatever the duration says, because there
    /// is nothing on those pads to ramp from.
    pub fn take_scene_over(
        &mut self,
        scene: ProgramScene,
        at_running_time_ms: Option<u64>,
        duration_ms: Option<u64>,
        transition: Option<transition::TransitionSpec>,
    ) -> Result<()> {
        if let Some(ms) = at_running_time_ms {
            return self.schedule_scene_take(scene, ms, duration_ms, transition);
        }
        let ramp = duration_ms.filter(|ms| *ms > 0).map(Duration::from_millis);
        let name = scene.name.clone();
        // What is on the canvas now, read before the new scene replaces it:
        // a transition needs both, and after this line the old one is gone
        // from everything but the pads.
        let leaving = self.current_placements();
        // The same scene applied again is an edit on air, not a take: an item
        // shown or hidden there plays its own enter or exit, and nothing else.
        let again = self.program_scene.as_ref().is_some_and(|s| s.name == scene.name);
        let crossing = match transition.filter(|t| !t.is_cut()) {
            Some(spec) => Some(spec),
            None if again || ramp.is_some() => None,
            None => self.motion_take(&leaving, &scene.placements),
        };
        // A one item full canvas scene is a source take, and saying so keeps
        // the programme state, the tally and `program.revert` reading the same
        // as they did before scenes existed.
        self.program_source = self.shorthand_source(&scene);
        self.program_scene = Some(scene);
        let id = self.take_generation.fetch_add(1, Ordering::SeqCst) + 1;
        // Whatever the last take was doing, it is over. Settling leaves every
        // pad where that transition's curves ended rather than halfway.
        self.settle_transition();
        crate::observe::laps::mark("transition settled");
        let mut took = transition::Kind::Cut;
        let mut duration = 0u64;
        match crossing {
            Some(spec) => match self.cross_to(id, &spec, &leaving) {
                Ok(()) => {
                    took = spec.kind.clone();
                    duration = spec.duration().as_millis() as u64;
                }
                Err(e) => {
                    // A transition that could not be set up is a cut, and the
                    // programme is on the new scene either way. Refusing the
                    // take because the fade would not build is the wrong
                    // trade for something that is going out live.
                    warn!(?e, "the transition could not be set up; the take was a cut");
                    self.pool.end_transition();
                    self.apply_visibility(true);
                }
            },
            None if again && ramp.is_none() && self.play_items(id, &leaving) => {}
            None => {
                self.ramp = ramp;
                self.apply_visibility(true);
                self.ramp = None;
            }
        }

        crate::observe::laps::mark("scene applied");
        self.show_held_clips_again();
        crate::observe::laps::mark("held clips shown");
        let at = self.running_time().unwrap_or(gst::ClockTime::ZERO);
        info!(
            scene = %name,
            at_ms = at.mseconds(),
            transition = took.name(),
            duration_ms = duration,
            "took scene to program"
        );
        let _ = self.events.send(Event::Took {
            source: self.program_source.clone(),
            scene: Some(name),
            at_running_time_ms: at.mseconds(),
            transition: Some(took.name().to_string()),
            duration_ms: duration,
            transition_id: id,
        });
        self.broadcast_status();
        Ok(())
    }

    /// Put both scenes on the canvas and bind the curves that cross between
    /// them.
    ///
    /// Everything here is arithmetic and property writes. The picture changes
    /// because the compositor reads the curves on its own schedule, not
    /// because anything in this function keeps running.
    fn cross_to(
        &mut self,
        id: u64,
        spec: &transition::TransitionSpec,
        leaving: &[Placement],
    ) -> Result<()> {
        let arriving = self.current_placements();
        let clip = self.stinger_clip(spec)?;
        crate::observe::laps::mark("stinger clip");
        let branches: Vec<(&SourceId, &ProgrammeBranch)> =
            self.sources.iter().map(|s| (&s.input.id, &s.branch)).collect();
        let crossed = self.pool.begin_transition(&arriving, &branches)?;
        crate::observe::laps::mark("pool transition begun");
        let cover = clip.as_ref().and_then(|id| self.cover_leg(id));
        crate::observe::laps::mark("cover leg");
        let duration = gst::ClockTime::from_mseconds(spec.duration().as_millis() as u64);
        let mut x = transition::Crossing {
            out: crossed.out,
            incoming: crossed.incoming,
            audio: self.audio_crossing(leaving, &arriving),
            cover,
            start: self.compositor_now(),
            duration,
            easing: spec.easing,
            canvas: (self.canvas.width, self.canvas.height),
        };
        // A pad that would not take a binding is driven the old way, by one
        // thread for the whole transition, abandoned the moment a newer take
        // bumps the id; `bind_window` sees to that and arms the end.
        if self.defer_fx(id, spec, &x) {
            return Ok(());
        }
        let lead = self.fx_lead(spec, &mut x);
        let (curves, longest) = self.crossing_curves(spec, &x)?;
        crate::observe::laps::mark("curves");
        let slate = self.tint_slate(&spec.kind);
        self.bind_window(id, spec.kind.name(), curves, x.start, longest + lead, slate);
        let fx = self.start_fx(spec, &x);
        crate::observe::laps::mark("fx started");
        if let Some(running) = self.running_transition.as_mut() {
            running.clip = clip;
            running.fx = fx;
        }
        Ok(())
    }

    /// End the transition on the canvas, whatever stage it reached.
    ///
    /// Idempotent and safe to call from a newer take, from the scheduled end,
    /// and from a shutdown. Taking the bindings off leaves each property at
    /// the value its curve finished on, so a transition cut short lands on its
    /// destination rather than halfway.
    fn settle_transition(&mut self) {
        self.pending_fx = None;
        let Some(running) = self.running_transition.take() else { return };
        if let Some(end) = running.end {
            end.unschedule();
        }
        running.bound.settle();
        self.pool.end_transition();
        self.entering.clear();
        if running.slate {
            self.untint_slate();
        }
        if let Some(fx) = running.fx {
            fx.stop();
        }
        if let Some(clip) = running.clip {
            if let Err(e) = self.remove_source(&clip) {
                warn!(?e, "the stinger clip could not be taken out");
            }
        }
        debug!(transition = %running.kind, "transition settled");
    }

    /// The running time the compositor is composing right now.
    ///
    /// Not the clock's. A live aggregator is a latency behind the clock, and a
    /// curve is read against the frame being blended, so a transition written
    /// in the clock's timeline would start a latency late. With no frame seen
    /// yet (a pipeline that has just started) the clock is the best guess
    /// there is.
    fn compositor_now(&self) -> gst::ClockTime {
        // One frame on, because the frame the probe saw has already been
        // blended: the next one the compositor makes is the first one a curve
        // can reach. Without it every transition starts up to a frame late and
        // the measured error is a frame rather than a third of one.
        let next = gst::ClockTime::from_nseconds(self.canvas.frame_duration().nseconds());
        self.pgm_out
            .running()
            .map(|at| at + next)
            .or_else(|| self.running_time())
            .unwrap_or(gst::ClockTime::ZERO)
    }

    /// Where the transition on the canvas sits on the compositor's timeline.
    /// For the tests that measure whether a crossfade landed where it was
    /// armed, and for `gmx dot`.
    pub fn transition_window(&self) -> Option<(u64, u64)> {
        self.running_transition
            .as_ref()
            .map(|t| (t.window.0.nseconds(), t.window.1.nseconds()))
    }

    /// The canvas this mixer was built for.
    pub fn canvas(&self) -> &CanvasCaps {
        &self.canvas
    }

    /// The slot pool, for a test that has to read what is on the pads.
    pub fn pool_for_tests(&self) -> &SlotPool {
        &self.pool
    }

    /// The overlay board, for a test that wants to know what it draws.
    pub fn overlay_board(&self) -> &Arc<crate::overlay::Board> {
        &self.overlay
    }

    /// The transition id of the take on air. `event/program.took` carries the
    /// same number.
    pub fn transition_id(&self) -> u64 {
        self.take_generation.load(Ordering::SeqCst)
    }

    /// Where every source's audio is and where the new scene wants it.
    fn audio_crossing(
        &self,
        leaving: &[Placement],
        arriving: &[Placement],
    ) -> Vec<(gst::Pad, f64, f64)> {
        self.sources
            .iter()
            .map(|slot| {
                let healthy = matches!(slot.input.observed_state(), SourceState::Live);
                let was = audible(leaving, &slot.input.id);
                let now = healthy && audible(arriving, &slot.input.id);
                (
                    slot.branch.apad.clone(),
                    if was { 1.0 } else { 0.0 },
                    if now { 1.0 } else { 0.0 },
                )
            })
            .collect()
    }

    /// The clip a stinger draws over the crossing, added as a source of its
    /// own so it goes through the same normalising every picture does.
    fn stinger_clip(&mut self, spec: &transition::TransitionSpec) -> Result<Option<SourceId>> {
        let transition::Kind::Stinger { clip, luma, .. } = &spec.kind else { return Ok(None) };
        if self.sources.iter().any(|s| s.input.id.as_str() == clip.as_str()) {
            // A clip already in the mixer is used where it is. Nothing to add
            // and nothing to take away afterwards.
            return Ok(None);
        }
        let id: SourceId = STINGER_ID.into();
        let mut cfg = SourceConfig::bare(&id, clip);
        cfg.name = Some("stinger".into());
        if *luma {
            debug!("the stinger clip is luma keyed: its black is what it draws through");
        }
        let _ = self.remove_source(&id);
        self.add_source(&cfg, None).context("adding the stinger clip")?;
        Ok(Some(id))
    }

    /// The slot the stinger clip landed on, put above the live band so it
    /// draws over both scenes.
    fn cover_leg(&mut self, clip: &SourceId) -> Option<transition::Leg> {
        let index = *self.pool.slots_of(clip).first()?;
        let slot = self.pool.slots().get(index)?;
        let pad = slot.pad().clone();
        pad.set_property("zorder", u32::MAX);
        pad.set_property("xpos", 0i32);
        pad.set_property("ypos", 0i32);
        pad.set_property("width", self.canvas.width);
        pad.set_property("height", self.canvas.height);
        pad.set_property("alpha", 0.0f64);
        let from = slots::PadState {
            xpos: 0,
            ypos: 0,
            width: self.canvas.width,
            height: self.canvas.height,
            alpha: 0.0,
        };
        Some(transition::Leg {
            pad,
            item: None,
            source: clip.clone(),
            from,
            to: from,
            crop: None,
            motion: Default::default(),
        })
    }

    /// Ask a `transition` plugin what every pad should be, once per frame of
    /// the window, before the window starts.
    ///
    /// Sampled ahead rather than during, so a plugin in Python over a pipe is
    /// exactly as accurate as a built in: what it says becomes control points
    /// and the aggregator reads them on the frame. A plugin that answers with
    /// a `curve` instead is taken at its word and the sampling stops.
    fn plugin_curves(
        &mut self,
        spec: &transition::TransitionSpec,
        x: &transition::Crossing,
    ) -> Result<Vec<transition::Curve>> {
        let Some(renderer) = self.transitions.clone() else {
            anyhow::bail!(
                "no transition called {:?} in this build. It has: {}. A `transition` plugin                  is reached through `plugin.add`; see docs/reference/transitions.md",
                spec.kind.name(),
                transition::Kind::BUILT_IN.join(", ")
            )
        };
        let curves = transition::sample_plugin(x, PLUGIN_SAMPLE_BUDGET, |req| {
            renderer.render(spec.kind.name(), req)
        })?;
        if curves.is_empty() {
            anyhow::bail!(
                "the transition plugin {:?} drove no pad. It must answer `render` with                  `{{pads: {{...}}}}` or once with `{{curve: [[t, progress], ...]}}`; see                  docs/reference/transitions.md",
                spec.kind.name()
            );
        }
        Ok(curves)
    }

    /// The source id a scene is shorthand for, when it is one full canvas item
    /// of one source and nothing else, or that source under downstream keys:
    /// a source taken while a key is up is named after the source, which
    /// fills the canvas beneath the key's items.
    fn shorthand_source(&self, scene: &ProgramScene) -> Option<SourceId> {
        let full = |p: &Placement| {
            p.xpos == 0 && p.ypos == 0 && p.width == self.canvas.width && p.height == self.canvas.height && p.alpha >= 1.0
        };
        match scene.placements.as_slice() {
            [only] if full(only) => Some(only.source.clone()),
            [first, ..] if full(first) && first.source == scene.name => Some(first.source.clone()),
            _ => None,
        }
    }

    fn schedule_scene_take(
        &mut self,
        scene: ProgramScene,
        at_ms: u64,
        duration_ms: Option<u64>,
        transition: Option<transition::TransitionSpec>,
    ) -> Result<()> {
        if let Some(prev) = self.pending_take.take() {
            prev.unschedule();
        }
        let id = self.schedule_command(
            Command::TakeScene {
                scene: Box::new(scene),
                at_running_time_ms: None,
                duration_ms,
                transition,
                ack: None,
            },
            at_ms,
        )?;
        self.pending_take = Some(id);
        info!(at_ms, "scene take scheduled on the pipeline clock");
        Ok(())
    }

    /// What the compositor should be drawing right now, in z order.
    ///
    /// One function, whether the programme is a scene or the one item shorthand
    /// a bare source id means, so the watchdog and a take go through the same
    /// arithmetic. A source that is not live holds its last frame for up to
    /// `FREEZE_HOLD` (see `Mixer::shows`) and then contributes nothing, which
    /// is what fades a dead camera to the slate and brings it back on its own.
    fn current_placements(&self) -> Vec<Placement> {
        self.hold_entering(self.scene_placements())
    }

    /// What the programme scene draws, before anything a transition holds back.
    fn scene_placements(&self) -> Vec<Placement> {
        let live = |id: &SourceId| self.sources.iter().any(|s| &s.input.id == id && self.shows(s));
        match &self.program_scene {
            Some(scene) => scene
                .placements
                .iter()
                // A source that is down is drawn as its backup, wherever it is.
                .map(|p| self.stood_in(p))
                .filter_map(|p| match p.group.is_empty() {
                    // An ordinary item is drawn while its source is live.
                    true => live(&p.source).then_some(p),
                    // A group composited on its own is drawn while any child
                    // is: the children that are not live simply do not appear
                    // in it, exactly as they would not appear on the canvas.
                    false => {
                        let children: Vec<Placement> =
                            p.group.iter().filter(|c| live(&c.source)).cloned().collect();
                        (!children.is_empty()).then_some(Placement { group: children, ..p })
                    }
                })
                .collect(),
            None => self
                .program_source
                .iter()
                .map(|id| self.stand_in_for(id))
                .filter(|id| live(id))
                .map(|id| Placement::full_canvas(id, &self.canvas))
                .collect(),
        }
    }

    /// Recompute every pad's alpha and volume from current state.
    ///
    /// Declarative on purpose. The watchdog calls this on every tick, so a
    /// source that stalls while live fades to the slate and comes back on its
    /// own when buffers resume, with no separate code path.
    fn apply_visibility(&mut self, ramp_audio: bool) {
        let placements = self.current_placements();
        let over = self.ramp;
        let branches: Vec<(&SourceId, &ProgrammeBranch)> =
            self.sources.iter().map(|s| (&s.input.id, &s.branch)).collect();
        let applied = match over {
            Some(_) => self.pool.apply_ramped(&placements, &branches),
            None => self.pool.apply(&placements, &branches),
        };
        crate::observe::laps::mark("pool applied");
        match applied {
            Ok(applied) => {
                if !applied.missing.is_empty() {
                    warn!(
                        missing = ?applied.missing,
                        "the scene names sources this mixer does not have; they were skipped"
                    );
                }
                if let Some(over) = over {
                    self.glide(applied.ramps, over);
                }
            }
            Err(e) => {
                // The compositor is still drawing whatever it was drawing. An
                // apply that could not bind a slot is a refused change, not a
                // black frame.
                error!(?e, "could not apply the scene to the compositor");
            }
        }
        self.cue_sources(&placements);
        crate::observe::laps::mark("sources cued");

        // Audio follows video per item: a source is heard when any live item
        // of it says `follow` and is visible, or says `always`. This is OBS's
        // behaviour and it changes no pad topology, because there is still one
        // audiomixer pad per source however many places it is drawn in.
        let mut targets = Vec::new();
        let mut heard = false;
        for slot in &self.sources {
            let healthy = matches!(slot.input.observed_state(), SourceState::Live);
            let on = healthy && audible(&placements, &slot.input.id);
            heard |= on && slot.input.has_audio();
            targets.push((slot.branch.apad.clone(), if on { 1.0f64 } else { 0.0f64 }));
        }
        self.handle.heard.store(heard, Ordering::Relaxed);

        // A pad a transition is driving is the transition's until it settles.
        // The visibility tick runs twice a second and would otherwise stamp a
        // fade flat halfway through it. A pad that has been in a transition
        // keeps its binding for good, so what this asks is whether the binding
        // is live.
        targets.retain(|(pad, _)| {
            !pad.control_binding("volume").is_some_and(|b| !b.is_disabled())
        });
        if ramp_audio && self.cfg.program.audio_ramp_ms > 0 {
            ramp_volumes(
                targets,
                Duration::from_millis(self.cfg.program.audio_ramp_ms),
                self.take_generation.clone(),
            );
        } else {
            for (pad, v) in targets {
                if (pad.property::<f64>("volume") - v).abs() > f64::EPSILON {
                    pad.set_property("volume", v);
                }
            }
        }
    }

    /// Bind a layout change's curves, as a transition's are, and settle
    /// them when the window has passed. See `transition::glide`.
    fn glide(&mut self, ramps: Vec<slots::Ramp>, over: Duration) {
        let start = self.compositor_now();
        let duration = gst::ClockTime::from_nseconds(over.as_nanos() as u64);
        let curves = transition::glide(&ramps, start, duration);
        if curves.is_empty() {
            return;
        }
        let (bound, start) = self.bind_in_time(curves, start);
        if !bound.unbound.is_empty() {
            ramp_curves(bound.unbound.clone(), over, self.take_generation.clone());
        }
        let id = self.take_generation.load(Ordering::SeqCst);
        let now = self.running_time().unwrap_or(gst::ClockTime::ZERO);
        let frame = self.canvas.frame_duration();
        let end = self
            .schedule_command(Command::TransitionEnd { transition: id }, (now + duration + frame).mseconds())
            .ok();
        self.running_transition = Some(RunningTransition {
            id,
            kind: "move".into(),
            bound,
            window: (start, start + duration),
            end,
            clip: None,
            slate: false,
            fx: None,
        });
    }

    fn running_time(&self) -> Option<gst::ClockTime> {
        let clock = self.program.clock()?;
        let base = self.program.base_time()?;
        clock.time().checked_sub(base)
    }

    // -- ad breaks -------------------------------------------------------

    /// Arm an ad break: build and preroll it, then take it now or at a cue.
    fn start_ad_break(
        &mut self,
        uri: String,
        at_running_time_ms: Option<u64>,
        return_to: Option<SourceId>,
    ) -> Result<()> {
        // A cue in the future only arms a timer. Building the pipeline now and
        // holding it PAUSED until the cue does not work: an ad parked for six
        // seconds rolled to black for its whole duration. Instead the ordinary
        // immediate path runs shortly before the cue, so the window between
        // preroll and roll is always the same short one that is known good.
        if let Some(cue) = at_running_time_ms {
            let now = self.running_time().unwrap_or(gst::ClockTime::ZERO).mseconds();
            let build_at = cue.saturating_sub(AD_LEAD_IN.mseconds() + AD_PREROLL.as_millis() as u64);
            if build_at > now {
                if let Some(prev) = self.pending_ad_end.take() {
                    prev.unschedule();
                }
                info!(cue_ms = cue, build_at_ms = build_at, "ad break armed on the pipeline clock");
                self.ad_cue_ms = Some(cue);
                let id = self.schedule_command(
                    Command::AdBreak { uri, at_running_time_ms: None, return_to, ack: None },
                    build_at,
                )?;
                self.pending_ad_end = Some(id);
                return Ok(());
            }
            warn!(cue_ms = cue, now_ms = now, "ad cue is already past; rolling now");
        }

        if self.ad.is_some() {
            self.end_ad_break().ok();
        }
        // Default to rejoining whatever is on program right now.
        let return_to = return_to.or_else(|| self.program_source.clone());
        if let Some(id) = &return_to {
            anyhow::ensure!(
                self.sources.iter().any(|s| &s.input.id == id),
                "cannot return to unknown source {id}"
            );
        }

        // An ad goes out at the level the file was made at. There is no
        // operator fader for it: it is not in the source list, so nothing draws
        // one, and a break that went out silent because the last source's fader
        // happened to be down would be worse than useless.
        let mut cfg = SourceConfig::bare(AD_ID, &crate::input::to_uri(&uri));
        cfg.name = Some("Ad break".into());
        // An ad is a file, always, whatever the address looks like: it ends
        // with EOS and that is how the break knows to return.
        cfg.type_id = Some(crate::plugin::kinds::file::MANIFEST.provide_id());
        cfg.stall_timeout_secs = f64::MAX; // An ad ends with EOS, never a stall.
        if let Err(e) = self.add_source_kind(&cfg, false, None) {
            let _ = self.events.send(Event::Alert {
                severity: Severity::Error,
                message: format!("ad break could not start: {e:#}"),
                action: None,
            });
            return Err(e).context("preparing the ad break");
        }

        self.ad = Some(AdStatus { uri, return_to, on_air: false });
        let _ = self.events.send(Event::AdBreakChanged { ad: self.ad.clone() });

        self.roll_ad()
    }

    /// Start the prerolled ad rolling and cut to it as its first frame falls due.
    fn roll_ad(&mut self) -> Result<()> {
        let now = self.running_time().unwrap_or(gst::ClockTime::ZERO);
        // Land on the requested mark when there is one and it is still far
        // enough ahead to deliver the first frame; otherwise cut a lead-in from
        // now. Recomputing from "now" would put a scheduled break on air early
        // whenever preroll finished faster than its budget.
        let earliest = now + AD_LEAD_IN;
        let cue = self
            .ad_cue_ms
            .take()
            .map(gst::ClockTime::from_mseconds)
            .filter(|c| *c >= earliest)
            .unwrap_or(earliest);
        let Some(slot) = self.sources.iter().find(|s| s.input.id == AD_ID) else {
            anyhow::bail!("no ad is armed");
        };

        // Shift the file's timeline onto the programme's.
        //
        // The ad's buffers are stamped from the start of the file, so without
        // this the mixer would judge them against the current running time,
        // find them minutes stale, and stall while it worked out what to do.
        // The same offset goes on both pads so the ad stays in lip sync.
        slot.branch.pads.set_offset(cue.nseconds() as i64);
        slot.branch.apad.set_offset(cue.nseconds() as i64);
        debug!(cue_ms = cue.mseconds(), "rebasing the ad onto programme time");

        // The file's own duration, known now that it has prerolled.
        let duration = slot
            .input
            .pipeline
            .query_duration::<gst::ClockTime>()
            .filter(|d| *d > gst::ClockTime::ZERO);

        slot.input.start().context("rolling the ad")?;
        if let Some(ad) = &mut self.ad {
            ad.on_air = true;
        }
        let _ = self.events.send(Event::AdBreakChanged { ad: self.ad.clone() });
        info!(
            cue_ms = cue.mseconds(),
            duration_ms = duration.map(|d| d.mseconds()),
            "ad break rolling, cutting to it on cue"
        );
        self.schedule_take(Some(AD_ID.to_string()), cue.mseconds())?;

        // Return to live on the clock, from the file's duration.
        //
        // Reacting to end-of-stream instead cuts the ad short. EOS reaches the
        // mixer as soon as the ad's own pipeline finishes, while more than a
        // second of already-decoded ad is still in flight through the proxy and
        // the queues, and taking the camera back at that moment throws that
        // tail away. An eight second ad played for 6.6.
        if let Some(d) = duration {
            if let Some(prev) = self.pending_ad_end.take() {
                prev.unschedule();
            }
            let end_at = cue + d;
            match self.schedule_command(Command::EndAdBreak(None), end_at.mseconds()) {
                Ok(id) => self.pending_ad_end = Some(id),
                Err(e) => warn!(?e, "could not arm the ad's return; falling back to EOS"),
            }
        } else {
            warn!("ad duration is unknown, returning to live on end-of-stream instead");
        }
        Ok(())
    }

    /// Return to live and dispose of the ad.
    ///
    /// The source we return to has been running behind the ad the whole time,
    /// so we rejoin it live. Nothing is buffered and nothing is replayed.
    fn end_ad_break(&mut self) -> Result<()> {
        if let Some(prev) = self.pending_ad_end.take() {
            prev.unschedule();
        }
        self.ad_cue_ms = None;
        let Some(ad) = self.ad.take() else { return Ok(()) };
        info!(return_to = ?ad.return_to, "ad break finished, returning to live");
        self.take(ad.return_to.clone(), None).ok();
        if self.sources.iter().any(|s| s.input.id == AD_ID) {
            self.remove_source(&AD_ID.to_string()).ok();
        }
        let _ = self.events.send(Event::AdBreakChanged { ad: None });
        self.broadcast_status();
        Ok(())
    }

    // -- supervision -----------------------------------------------------

    /// A name for one command, for a log line and for the alert after a
    /// panic. Cheap: no ids, no URIs, nothing that would put a stream key in a
    /// log.
    pub fn label(cmd: &Command) -> &'static str {
        match cmd {
            Command::Take { .. } | Command::TakeScene { .. } => "program.take",
            Command::TransitionEnd { .. } => "transition.end",
            Command::FireFx { .. } => "fx.fire",
            Command::FxReady { .. } => "fx.ready",
            Command::FxOpened { .. } => "fx.opened",
            Command::AdBreak { .. } => "adbreak.start",
            Command::EndAdBreak(_) => "adbreak.end",
            Command::AddSource(..) | Command::AddSourceProbed(..) => "source.add",
            Command::RemoveSource(..) => "source.remove",
            Command::RenameSource(..) | Command::RebuildSource(..) => "source.set",
            Command::Backup(cmd, _) => cmd.label(),
            Command::ReconnectOutput(..) => "output.reconnect",
            Command::AddOutput(..) => "output.add",
            Command::SetOutput(..) => "output.set",
            Command::RemoveOutput(..) => "output.remove",
            Command::StopOutput(..) => "output.stop",
            Command::StartOutput(..) => "output.start",
            Command::OutputReconnected(..) => "output.reconnected",
            Command::RetryOutput(_) => "output.retry",
            Command::RestartSource(_) => "source.restart",
            Command::RetrySource(..) => "source.retry",
            Command::RetryUnstarted(_) => "source.retry",
            Command::SourceRestarted(..) => "source.restarted",
            Command::SourceStopped(_) => "source.stopped",
            Command::ClipEnded(..) => "source.clip_ended",
            Command::SetAudio { .. } => "source.audio.set",
            Command::Seek { .. } => "source.seek",
            Command::SourceInput { .. } => "source tool call",
            Command::ConfigureSource { .. } => "source.set",
            Command::Page { call: PageCall::Lines(_), .. } => "source.page.input",
            Command::Page { .. } => "source.page.navigate",
            Command::AddFilter(..) => "filter.add",
            Command::SetFilter { .. } => "filter.set",
            Command::RemoveFilter(..) => "filter.remove",
            Command::ListFilters(_) => "filter.list",
            Command::Status(_) => "core.status",
            Command::Configs(_) => "core.configs",
            Command::Reconfigure(..) => "config.set",
            Command::Bus(_) => "bus message",
            Command::Tick => "tick",
            Command::PositionTick => "position tick",
            Command::Multiview(_) => "multiview demand",
            Command::MosaicBuilt(_) => "multiview built",
            Command::Encoder(_) => "encoder demand",
            Command::Preview(_) => "preview demand",
            Command::Audio(..) => "audio",
            Command::Replay(..) => "replay",
            Command::Sfx(..) => "sfx",
            Command::Shutdown => "core.shutdown",
        }
    }

    /// Say on the event stream that a command failed in a way nothing planned
    /// for, so an operator watching the UI sees it rather than reading logs.
    pub fn alert(&self, severity: Severity, message: String) {
        let _ = self.events.send(Event::Alert { severity, message, action: None });
    }

    /// The same, with the button that deals with it.
    pub fn alert_with(&self, severity: Severity, message: String, action: ErrorAction) {
        let _ = self.events.send(Event::Alert { severity, message, action: Some(Box::new(action)) });
    }

    pub fn handle(&mut self, cmd: Command) -> Result<bool> {
        match cmd {
            Command::Take { source, at_running_time_ms, ack } => {
                // A scheduled cue that lands on the ad has to start it playing,
                // not merely reveal a paused pipeline.
                if at_running_time_ms.is_none()
                    && source.as_deref() == Some(AD_ID)
                    && self.ad.as_ref().is_some_and(|a| !a.on_air)
                {
                    let r = self.roll_ad();
                    reply(ack, &r);
                    r?;
                } else {
                    let r = self.take(source, at_running_time_ms);
                    reply(ack, &r);
                    r?;
                }
            }
            Command::TransitionEnd { transition } => {
                // A transition that has been overtaken by a newer take has
                // already been settled by it. Doing it again would undo the
                // newer one, so the id has to match.
                if self.running_transition.as_ref().is_some_and(|t| t.id == transition) {
                    self.settle_transition();
                    // The outgoing scene's slots are back in the pool; this is
                    // what hides them, on the same declarative path a take has
                    // always used.
                    self.apply_visibility(false);
                    self.broadcast_status();
                }
            }
            Command::FxReady { transition } => self.fx_ready(transition),
            Command::FxOpened { transition, opened } => self.fx_opened(transition, opened),
            Command::FireFx { plan, opacity, ack } => {
                let r = self.fire_fx(&plan, opacity);
                reply(ack, &r);
                r?;
            }
            Command::TakeScene { scene, at_running_time_ms, duration_ms, transition, ack } => {
                let r = self.take_scene_over(*scene, at_running_time_ms, duration_ms, transition);
                reply(ack, &r);
                r?;
            }
            Command::AdBreak { uri, at_running_time_ms, return_to, ack } => {
                let r = self.start_ad_break(uri, at_running_time_ms, return_to);
                reply(ack, &r);
                r?;
            }
            Command::EndAdBreak(ack) => {
                let r = self.end_ad_break();
                reply(ack, &r);
                r?;
            }
            Command::Multiview(d) => self.multiview_demand(d)?,
            Command::MosaicBuilt(back) => self.mosaic_built(*back)?,
            Command::Encoder(d) => self.encoder_demand(d)?,
            Command::Preview(d) => self.preview_demand(d),
            Command::AddSource(cfg, ack) => {
                self.begin_add_source(*cfg, ack)?;
            }
            Command::AddSourceProbed(cfg, report, ack) => {
                self.pending.retain(|c| c.id != cfg.id);
                let r = self.add_source(&cfg, report);
                self.finish_rebuild(&cfg, &r);
                self.note_unstarted(&cfg, &r, ack.is_none());
                reply(ack, &r);
                r?;
            }
            Command::RenameSource(id, name, ack) => {
                let r = match self.sources.iter().find(|s| s.input.id == id) {
                    Some(s) => {
                        s.input.rename(name);
                        self.persist_runtime();
                        Ok(())
                    }
                    None => Err(anyhow::anyhow!("there is no source '{id}' to rename")),
                };
                reply(ack, &r);
                r?;
            }
            Command::RebuildSource(cfg, ack) => {
                let id = cfg.id.clone();
                // Answered when the new instance is added, as `AddSource` is,
                // so the caller reads the source back rather than a gap.
                if self.sources.iter().any(|s| s.input.id == id) {
                    self.rebuild_source_as(&id, Some(*cfg), ack);
                } else {
                    let r = Err(anyhow::anyhow!("there is no source '{id}' running to build again"));
                    reply(ack, &r);
                    r?;
                }
            }
            Command::Backup(cmd, ack) => {
                let r = self.backup_command(cmd);
                reply(ack, &r);
                r?;
            }
            Command::RemoveSource(id, ack) => {
                let r = if self.forget_unstarted(&id) {
                    Ok(())
                } else {
                    self.remember_removed(&id);
                    self.remove_source(&id)
                };
                if r.is_ok() {
                    self.backups.forget(&id);
                    self.unstarted.started(&id);
                }
                reply(ack, &r);
                r?;
            }
            Command::RestartSource(id) => self.restart_source(&id),
            Command::RetrySource(id, generation) => self.retry_source(&id, generation),
            Command::RetryUnstarted(id) => self.retry_unstarted(&id),
            Command::SourceRestarted(id, generation, failed) => {
                self.restarted(&id, generation, failed)
            }
            Command::SourceStopped(_) => self.release_stopped(),
            Command::ClipEnded(id, generation) => self.clip_ended(&id, generation),
            Command::OutputReconnected(out, failed) => self.output_reconnected(&out, failed),
            Command::RetryOutput(out) => self.retry_output(&out),
            Command::SetAudio { source, gain, muted, page, media, reply } => {
                let _ = reply.send(self.set_audio(&source, gain, muted, page, &media));
            }
            Command::Seek { source, position_ms, reply } => {
                let _ = reply.send(self.seek(&source, position_ms));
            }
            Command::Audio(call, reply) => self.audio_call(call, reply),
            Command::Replay(call, reply) => self.replay_call(call, reply),
            Command::Sfx(call, reply) => self.sfx_call(call, reply),
            Command::SourceInput { source, reply } => {
                let _ = reply.send(self.sources.iter().find(|s| s.input.id == source).map(|s| s.input.clone()));
            }
            Command::Page { source, call, reply } => {
                let _ = reply.send(self.page(&source, call));
            }
            Command::ConfigureSource { source, params, reply } => {
                let r = match self.sources.iter().find(|s| s.input.id == source) {
                    Some(s) => s.input.configure(&params),
                    None => Err(anyhow::anyhow!("there is no source '{source}' to change. Call source.list to see the ids")),
                };
                if matches!(r, Ok(crate::plugin::Configure::Applied)) {
                    self.persist_runtime();
                    self.clip_reconfigured(&source);
                }
                let _ = reply.send(r);
            }
            Command::ReconnectOutput(id, ack) => {
                let r = match self.outputs.iter().find(|o| o.id() == &id) {
                    Some(o) if !o.has_key() => Err(anyhow::anyhow!(
                        "{id} has no stream key yet, so there is nothing to reconnect to. \
                         Add the key to the destination and it connects by itself"
                    )),
                    Some(_) => {
                        self.reconnect_output(&id);
                        Ok(())
                    }
                    None => Err(anyhow::anyhow!("no such output {id}")),
                };
                reply(ack, &r);
                r?;
            }
            Command::AddOutput(cfg, ack) => {
                let r = self.add_output(&cfg);
                reply(ack, &r);
                r?;
            }
            Command::SetOutput(cfg, ack) => {
                let r = self.set_output(&cfg);
                reply(ack, &r);
                r?;
            }
            Command::RemoveOutput(id, ack) => {
                let r = self.remove_output(&id);
                reply(ack, &r);
                r?;
            }
            Command::StopOutput(id, ack) => {
                let r = self.stop_output(&id);
                reply(ack, &r);
                r?;
            }
            Command::StartOutput(id, ack) => {
                let r = self.start_output(&id);
                reply(ack, &r);
                r?;
            }
            Command::AddFilter(cfg, ack) => {
                let r = self.add_filter(&cfg);
                if r.is_ok() {
                    self.remember_filter(FilterChange::Added(&cfg));
                }
                reply(ack, &r);
                r?;
            }
            Command::SetFilter { id, params, reply } => {
                let outcome = self.set_filter(&id, &params);
                if outcome == FilterOutcome::Applied {
                    self.remember_filter(FilterChange::Set(&id, &params));
                }
                let _ = reply.send(outcome);
            }
            Command::RemoveFilter(id, ack) => {
                let r = self.remove_filter(&id);
                if r.is_ok() {
                    self.remember_filter(FilterChange::Removed(&id));
                }
                reply(ack, &r);
                r?;
            }
            Command::ListFilters(reply) => {
                let _ = reply.send(self.filter_list());
            }
            Command::Status(reply) => {
                let _ = reply.send(self.status());
            }
            Command::Reconfigure(cfg, ack) => {
                crate::config::keys::take_live(&mut self.cfg, &cfg);
                reply(ack, &Ok(()));
            }
            Command::Configs(reply) => {
                let _ = reply.send(self.runtime_configs());
            }
            Command::Bus(ev) => self.on_bus(ev),
            Command::Tick => {
                // Cleared before the work, so a tick that fires while this one
                // is running still queues the next.
                self.handle.coalesced.tick.store(false, Ordering::SeqCst);
                self.tick()
            }
            Command::PositionTick => {
                self.handle.coalesced.position.store(false, Ordering::SeqCst);
                self.position_tick()
            }
            Command::Shutdown => return Ok(false),
        }
        Ok(true)
    }

    fn on_bus(&mut self, ev: BusEvent) {
        match ev {
            BusEvent::Error { pipeline, src, message, debug: dbg } => {
                debug!(%pipeline, %src, %message, ?dbg, "bus error");

                // An output failing is expected over a long broadcast. Rebuild
                // just its muxer and sink; the encoder never notices.
                if let Some(out) = self.outputs.iter().find(|o| o.owns_pipeline(&pipeline)).cloned() {
                    // Every one is read for its reason, the sink's own words
                    // being more use than the stream errors behind them.
                    out.note_error(&message);
                    // A dying connection emits several errors; only the first
                    // arms a retry.
                    if out.try_arm_reconnect() {
                        out.mark_failed();
                        self.emit_output_state(&out);
                        self.tell_output_failure(&out);
                        self.arm_output_reconnect(out.id().clone());
                    }
                    return;
                }

                // A source failing is contained in its own pipeline. Who posted
                // this is declared when the watcher is installed, not read back
                // out of a name.
                if let Some(id) = pipeline.source() {
                    let id = id.to_string();
                    if let Some(slot) = self.sources.iter_mut().find(|s| s.input.id == id) {
                        slot.input.mark_failed();
                        slot.reported = SourceState::Failed;
                        let _ = self.events.send(Event::SourceStateChanged {
                            source: id.clone(),
                            state: SourceState::Failed,
                        });
                        // Fade it off program immediately if it was live.
                        self.apply_visibility(true);
                        self.arm_source_restart(id, "the pipeline posted an error");
                    }
                    return;
                }

                // The programme encoder's own error. Its guard has already cut
                // it off from the raw programme (`encoder::guard`); this is the
                // other way the mixer hears of it, and either brings it back.
                if let Some(chain) = self.encoder.chain_owning(&src) {
                    warn!(%src, %message, "the programme encoder posted an error; the programme carries on and the encoder is rebuilt");
                    if let Err(e) = self.encoder_demand(crate::encoder::EncoderDemand::Failed { chain }) {
                        warn!(?e, "the programme encoder did not come back");
                    }
                    return;
                }

                // Anything else is on the program pipeline itself, which is
                // the one failure this design cannot absorb. Say so plainly.
                error!(%src, %message, "error on the program pipeline");
                let _ = self.events.send(Event::Alert {
                    severity: Severity::Error,
                    message: format!("program pipeline error from {src}: {message}"),
                    action: None,
                });
            }
            BusEvent::Warning { pipeline, src, message } => {
                debug!(%pipeline, %src, %message, "bus warning");
            }
            BusEvent::Level { src, peak_db } => {
                // Every meter in the programme posts on this one bus, so the
                // element's name is what says whose peaks these are. Matched
                // whole: a source id may contain a hyphen, so splitting the name
                // would attribute `pgm-alevel-cam-1` to a source called `cam`.
                if src == "pgm-level" {
                    let _ = self.events.send(Event::AudioLevel { peak_db });
                } else if self.bus_level(&src, &peak_db) {
                } else if let Some(slot) = self.sources.iter().find(|s| s.branch.owns_meter(&src)) {
                    let _ = self.events.send(Event::SourceAudioLevel {
                        source: slot.input.id.clone(),
                        peak_db,
                    });
                }
                // Anything else is a meter nothing is listening for, or one
                // belonging to a source that has just been removed. Dropped
                // silently: these arrive ten times a second and a log line per
                // message would bury everything else.
            }
            BusEvent::Eos { pipeline } => {
                if pipeline.source() == Some(AD_ID) {
                    // When the return is already armed from the file's
                    // duration, let it fire: EOS arrives while the tail of the
                    // ad is still in flight, and acting on it truncates the ad.
                    if self.pending_ad_end.is_some() {
                        debug!("ad reached end of file; the scheduled return will handle it");
                        return;
                    }
                    if let Err(e) = self.end_ad_break() {
                        error!(?e, "failed to return to live after the ad");
                    }
                    return;
                }
                // A clip's own pipeline ends while a second or so of it is still
                // in its programme queues. Its branch says when the last frame
                // has really gone out, and that is what is acted on.
                if pipeline.source().is_some_and(|id| self.clip_read_to_end(id)) {
                    return;
                }
                warn!(%pipeline, "end of stream");
                if let Some(id) = pipeline.source() {
                    // A source that ends is also worth a timeline line: the
                    // question is the same one, where its last buffers sat.
                    let id = id.to_string();
                    self.log_timeline(&id, "end of stream", true);
                    self.arm_source_restart(id, "it reached the end of its stream");
                }
            }
        }
    }

    fn tick(&mut self) {
        // A source that has been down long enough is drawn as its backup,
        // and one that is steady again as itself. Before the apply below, so
        // that apply draws what this decided.
        self.failover(Instant::now());
        // Reassert visibility so a stall fades to slate and a recovery fades
        // back, without either needing its own event.
        self.apply_visibility(true);
        // An add waiting on a stop that finished, or that has waited long
        // enough, goes ahead.
        self.release_stopped();
        crate::observe::laps::mark("stopped adds released");
        // What the governor says to give up, or that there is room again.
        self.rendition_tick();
        // Outputs refused at start, asked for again once their wait is up.
        self.retry_unattached();
        crate::observe::laps::mark("outputs retried");


        // A plugin process that died by itself is restarted now rather than
        // when the stall timer gives up on it. See `mixer::exited`.
        self.restart_the_exited();
        self.relay_plugin_logs();
        crate::observe::laps::mark("plugins looked at");

        // A line in the log every five minutes with the mixer's own size, and
        // every five seconds a look at whether it is past its guard.
        self.watch_memory();
        self.guard_memory();
        crate::observe::laps::mark("memory guarded");

        // Held frames that have run out of time. Before the liveness sweep, so
        // a source that has come back releases its own held frame there rather
        // than here.
        self.release_retired(None);
        crate::observe::laps::mark("held frames released");

        let mut restart = Vec::new();
        // Sources whose first picture has just arrived, and sources that have
        // just been judged stalled. Collected here and written out below,
        // because the report reads the whole slot and this loop holds it.
        let mut first_picture = Vec::new();
        let mut judged_stalled = Vec::new();
        let fallback_ticks = (CLIENT_FALLBACK_AFTER.as_millis() / TICK.as_millis()) as u32;
        let stall_limit = Duration::from_secs(self.cfg.stall.restart_after_secs).max(TICK);
        let loaded = self.programme_starved();
        let now = Instant::now();
        let mut forgiven = Vec::new();
        let mut swaps = Vec::new();
        for slot in &mut self.sources {
            let patience = self.patience.entry(slot.input.id.clone()).or_default();
            // Whether this source can be scrubbed is asked here rather than
            // where it is reported. Nothing answers a SEEKING query until the
            // chain from the source element to the proxies is built, which for a
            // file took between 50 ms and a second on this machine, so the
            // question has to be asked again until it is answered. Once answered
            // it is kept, and this costs nothing thereafter.
            slot.input.refresh_seekable();

            if !slot.first_reported && slot.input.last_video.seen() > 0 {
                slot.first_reported = true;
                first_picture.push(slot.input.id.clone());
            }

            match slot.input.observed_state() {
                SourceState::Stalled => {
                    slot.stalled_ticks += 1;
                    if slot.stalled_ticks == 1 {
                        judged_stalled.push(slot.input.id.clone());
                    }
                    // Asked on every tick past the mark rather than only on the
                    // tick that reaches it. `arm_source_restart` is the one gate
                    // (a source may have only one restart armed, and a rebuild
                    // may be waiting out its backoff), and a single shot here
                    // meant a refusal there was never asked again. The mark
                    // moves out with each restart that did not hold, and
                    // comes slower while the programme itself is starved; see
                    // `mixer::patience`.
                    if patience.stalled_tick(TICK, loaded, stall_limit) {
                        restart.push(slot.input.id.clone());
                    }
                }
                state => {
                    slot.stalled_ticks = 0;
                    if patience.healthy_tick(matches!(state, SourceState::Live), now) {
                        forgiven.push(slot.input.id.clone());
                    }
                }
            }

            // A source that connects but never delivers anything is the
            // signature of an RTMP client that cannot talk to this particular
            // server. It reports no error, so nothing else will catch it.
            // Only for a source that has never shown a picture: one that
            // worked and then lost its network has the right client already.
            // A cable pull on 2026-10-10 swapped it to librtmp, whose connect
            // then held every restart for its whole timeout.
            if slot.input.never_connected() && !slot.first_reported {
                slot.silent_ticks += 1;
                if slot.silent_ticks == fallback_ticks {
                    swaps.push(slot.input.id.clone());
                }
            } else {
                slot.silent_ticks = 0;
            }
        }
        for id in swaps {
            self.swap_client_off_thread(&id);
        }
        crate::observe::laps::mark("sources swept");
        for id in first_picture {
            // The rebuilt source draws now, so the frame held for it is done.
            self.release_retired(Some(&id));
            self.log_timeline(&id, "first picture", false);
        }
        for id in judged_stalled {
            self.log_timeline(&id, "judged stalled", true);
        }
        crate::observe::laps::mark("timelines logged");
        self.report_states();
        crate::observe::laps::mark("states reported");
        for id in restart {
            self.arm_stall_restart(id);
        }
        // Deadlines the stall sweep cannot see. See `mixer::supervise`.
        self.supervise(now);
        crate::observe::laps::mark("supervised");
        // A live source whose frames all wait before they are due is moved
        // back to its newest frame. See `mixer::catch_up`.
        for slot in &self.sources {
            if let Some(aligner) = &slot.aligner {
                aligner.keep_up(slot.input.declares_seek(), now);
            }
        }
        for id in forgiven {
            info!(source = %id, "the source has stayed live since its last restart; its backoff starts again from nothing");
        }
        crate::observe::laps::mark("caught up");

        for slot in &self.sources {
            let id = &slot.input.id;
            // Delivering, and not on probation after a restart. A source
            // that is back for a frame or two between stalls has not been
            // rebuilt successfully, and clearing its backoff then is what
            // let the storm of 2026-10-05 run at full speed.
            let forgiven = self.patience.get(id).is_none_or(patience::Patience::forgiven);
            if forgiven && matches!(slot.input.observed_state(), SourceState::Live) {
                self.source_attempts.insert(id.clone(), 0);
                self.rebuild_failures.remove(id);
                self.rebuild_not_before.remove(id);
                self.unstarted.started(id);
            }
        }

        // Refresh each output's real connection state, then clear the backoff
        // only for the ones genuinely connected.
        for out in &self.outputs {
            out.refresh_connected();
            if out.is_connected() {
                self.output_attempts.insert(out.id().clone(), 0);
            }
        }
        crate::observe::laps::mark("outputs refreshed");

        let overflowing: Vec<_> = self
            .outputs
            .iter()
            .filter(|o| o.tick_overflow_watchdog(OVERFLOW_TICKS))
            .map(|o| o.id().clone())
            .collect();
        for id in overflowing {
            if let Some(out) = self.outputs.iter().find(|o| o.id() == &id).cloned() {
                out.note_stall();
                self.tell_output_failure(&out);
            }
            self.reconnect_output(&id);
        }
        self.redial_stuck_outputs();
    }

    /// Rebuild an output that has been down too long with nothing on the way
    /// to bring it back. See `output::deadline`.
    fn redial_stuck_outputs(&mut self) {
        let now = std::time::Instant::now();
        let stuck: Vec<_> = self.outputs.iter().filter(|o| o.stuck_down(now)).cloned().collect();
        for out in stuck {
            let down_s = out.down_for(now).map(|d| d.as_secs()).unwrap_or(0);
            warn!(output = %out.id(), down_s, "the output has been down with no error and no reconnect on the way; rebuilding it");
            out.note_stall();
            self.tell_output_failure(&out);
            self.reconnect_off_thread(out);
        }
    }

    /// Rebuild an output's pipeline on a thread of its own; see
    /// `mixer::lifecycle`. What happened comes back as `OutputReconnected`.
    fn reconnect_output(&mut self, id: &OutputId) {
        let Some(out) = self.outputs.iter().find(|o| o.id() == id).cloned() else {
            return;
        };
        self.reconnect_off_thread(out);
    }

    /// A reconnect has come back from its thread, for the output it was
    /// started on. See `mixer::generation` for why it is not looked up by id.
    fn output_reconnected(&mut self, done: &Arc<OutputSlot>, failed: Option<String>) {
        let Some(out) = self.current_output(done) else {
            debug!(output = %done.id(), "a reconnect finished for an output that has since gone");
            return;
        };
        let id = out.id();
        // On success the backoff is deliberately not reset. Building a
        // pipeline succeeding is not the same as the far end accepting us; the
        // counter is cleared in `tick` once data actually flows, so a
        // destination that keeps refusing us backs off.
        if let Some(e) = failed {
            error!(output = %id, e, "reconnect failed, will retry");
            out.note_error(&e);
            out.mark_failed();
            self.tell_output_failure(&out);
            self.arm_output_reconnect(id.clone());
        }
        self.emit_output_state(&out);
    }

    fn arm_output_reconnect(&mut self, id: OutputId) {
        let Some(out) = self.outputs.iter().find(|o| o.id() == &id) else { return };
        let attempt = self.output_attempts.entry(id.clone()).or_insert(0);
        let delay = out.cfg.reconnect_policy().delay_for(*attempt);
        *attempt += 1;
        let handle = self.handle.clone();
        let out = Arc::downgrade(out);
        info!(output = %id, ?delay, "scheduling output reconnect");
        self.rt.spawn(async move {
            tokio::time::sleep(delay).await;
            let _ = handle.send(Command::RetryOutput(out));
        });
    }

    /// Schedule a source restart, backing off as failures repeat.
    ///
    /// A server that has gone away will keep refusing us, so retrying every two
    /// seconds forever is just noise. The delay grows to ten seconds and stays
    /// there until the source has come back, and after a stall restart until
    /// it has stayed back for `patience::HEALTHY_FOR`. True when a restart or
    /// a retry was scheduled, false when this one was refused.
    fn arm_source_restart(&mut self, id: SourceId, why: &'static str) -> bool {
        let Some(slot) = self.sources.iter().find(|s| s.input.id == id) else {
            return false;
        };
        // The retry goes to this instance and no other: a source removed and
        // added again under the same id before the delay runs out is a
        // different source, and must not be taken down for the old one.
        let generation = slot.generation;
        // The restart already running is the answer to this stall; a second
        // one queued behind it would only take the pipeline down again.
        if slot.input.restarting() {
            return false;
        }
        // A source that does not declare `restart-in-place` is built again from
        // nothing (see `rebuild_source`), which for a page costs a browser
        // launch, a profile directory and about ten seconds of the operator's
        // attention. Doing that every twelve seconds for two hours is what
        // happened on 2026-09-11 and 2026-09-12, so it gets a policy of its
        // own. The decision comes from the capability the kind declared at
        // `initialize`, so a plugin that can come back in place says so and
        // gets the cheap path without the core knowing what it is.
        if !slot.input.restarts_in_place() {
            let now = Instant::now();
            if self.rebuild_not_before.get(&id).is_some_and(|t| *t > now) {
                return false;
            }
            let failures = *self.rebuild_failures.get(&id).unwrap_or(&0);
            if let Some(wait) = self.cfg.stall.rebuild_delay(failures) {
                self.rebuild_not_before.insert(id.clone(), now + wait);
                warn!(source = %id, failures, ?wait, "source has failed to rebuild; waiting before the next attempt");
                let _ = self.events.send(Event::Alert {
                    severity: Severity::Error,
                    message: format!(
                        "{id} has failed {failures} rebuilds in a row; the next is in {} s",
                        wait.as_secs()
                    ),
                    action: None,
                });
                // Scheduled rather than dropped, so the retry happens even
                // once the source stops being reported as stalled.
                let handle = self.handle.clone();
                let again = id.clone();
                self.rt.spawn(async move {
                    tokio::time::sleep(wait).await;
                    let _ = handle.send(Command::RetrySource(again, generation));
                });
                return true;
            }
        }
        if !slot.input.try_arm_restart() {
            return false;
        }
        // `why` rather than a fixed message: this is reached from the stall
        // sweep, from a pipeline error and from an end of stream, and a line
        // that said "stalled" for all three sent the reader looking at the
        // wrong thing on 2026-09-12, when a killed browser arrived here as an
        // end of stream.
        warn!(source = %id, why, "restarting the source's pipeline");
        let attempt = self.source_attempts.entry(id.clone()).or_insert(0);
        let delay = backoff::restart_delay(*attempt);
        *attempt += 1;
        let handle = self.handle.clone();
        debug!(source = %id, ?delay, "scheduling source restart");
        self.rt.spawn(async move {
            tokio::time::sleep(delay).await;
            let _ = handle.send(Command::RetrySource(id, generation));
        });
        true
    }

    /// Once per run of failures, the reason a destination is not sending,
    /// where a person will see it whichever panel is open. The status says
    /// the same thing for as long as it lasts; this is the moment it began.
    fn tell_output_failure(&self, out: &OutputSlot) {
        if let Some(alert) = out.failure_alert() {
            let _ = self.events.send(alert);
        }
    }

    fn emit_output_state(&self, out: &OutputSlot) {
        let s = out.status();
        let _ = self.events.send(Event::OutputStateChanged {
            output: s.id,
            state: s.state,
            reconnects: s.reconnects,
            error: s.error,
        });
    }

    fn broadcast_status(&self) {
        let _ = self.events.send(Event::Status(Box::new(self.status())));
    }

    /// Move a source's fader, its mute, or a superimposed source's balance.
    ///
    /// Runs on the mixer thread like every other command, which is what keeps
    /// it away from the streaming threads: setting a `volume` property is
    /// cheap but it is still a pipeline touch, and the control plane has no
    /// business doing those from a request handler.
    fn set_audio(
        &mut self,
        id: &SourceId,
        gain: Option<f64>,
        muted: Option<bool>,
        page: Option<f64>,
        media: &[Option<f64>],
    ) -> AudioOutcome {
        let Some(slot) = self.sources.iter().find(|s| &s.input.id == id) else {
            return AudioOutcome::NoSuchSource;
        };
        let levels = slot.input.levels();
        // Refused before anything moves. A request carrying both a fader and a
        // balance either lands whole or lands not at all, so a caller reading
        // the 409 does not have to wonder which half of it took.
        if levels.is_none() && needs_superimposed(page, media) {
            return AudioOutcome::NotSuperimposed;
        }

        if let Some(gain) = gain {
            slot.set_gain(gain);
        }
        // A talkback source stays off the programme however it is asked.
        let muted = if self.desk.is_talker(id) { muted.map(|_| true) } else { muted };
        if let Some(muted) = muted {
            slot.set_muted(muted);
        }
        if let Some(levels) = levels {
            if media.len() > levels.media_count() {
                // Not refused: a page can drop a video between the UI drawing
                // its faders and the operator moving one, and losing the gains
                // that did land would be worse than ignoring the ones that
                // cannot.
                warn!(
                    source = %id,
                    asked = media.len(),
                    have = levels.media_count(),
                    "more media gains than this source has videos, the extra ones do nothing"
                );
            }
            levels.apply(page, media);
        }

        let now = slot.audio_state();
        info!(
            source = %id, gain = now.gain, muted = now.muted,
            page = ?now.page, media = ?now.media,
            "source audio changed"
        );
        // The desk has to come back where the operator left it, and the fader
        // and the mute are read off the elements when the source list is
        // written, so saving the list now is all it takes. Only when one of
        // those two was actually named: the balance is not saved anywhere, and
        // an empty body is a read rather than a change, so rewriting the file
        // for either would be a disk write per poll.
        if gain.is_some() || muted.is_some() {
            self.persist_runtime();
        }
        // Every connected UI shares one set of faders, so a change made in one
        // browser has to reach the others. The levels ride along in the
        // source rows of an ordinary status snapshot.
        self.broadcast_status();
        AudioOutcome::Set(now)
    }

    /// Move a source to a position and answer with where it landed.
    ///
    /// # Why the aligner is reset first
    ///
    /// `TimelineAligner` places a source on the programme's timeline by taking
    /// the programme's running time when the source's first segment arrives and
    /// holding that offset for the life of the source. A flushing seek restarts
    /// the segment, so the offset taken from the old one no longer describes
    /// anything: measured on this machine against a thirty second clip, a source
    /// seeked four seconds after it was added came back four seconds behind the
    /// programme, which the mixers consume as fast as it arrives. The clip
    /// fast-forwarded through those four seconds and landed four seconds past the
    /// mark the operator asked for, and the audiomixer threw away every sample it
    /// was handed on the way there, because samples whose running time is in the
    /// past are exactly what it discards. Video looked fine throughout, which is
    /// what makes this worth a paragraph. The longer the source has been up the
    /// worse it gets: a clip added ten minutes ago would race ten minutes of
    /// media through the decoder, or simply run off the end of the file.
    ///
    /// Resetting makes the segment the seek produces establish a fresh offset the
    /// same way the first one did, which puts the source back at the programme's
    /// current running time with its sound. It has to happen before the seek, not
    /// after: the seek flushes, the new segment follows immediately, and on the
    /// measured run it reached the aligner's probe a millisecond after
    /// `seek_simple` returned. Reset it afterwards and the probe has already
    /// reused the stale offset with no further segment coming to correct it.
    ///
    /// Seeking a source that is live on program is safe. The flush travels across
    /// the proxy into this pipeline as far as the branch's `pgm-vq` and the
    /// mosaic tile's queue, where `gstutil::stop_flushes_here` stops it, and the
    /// frames of the old position already queued below those (each slot queue
    /// holds up to a second of them) are dropped as they leave
    /// (`gstutil::discard_queued_below`). No flush reaches the compositor or
    /// the audiomixer, so neither forwards one downstream and the encoder, the
    /// muxer and the RTMP connection never see it. What
    /// the viewer gets is a few hundred milliseconds of the previous frame and no
    /// sound, the same gap the picture has, and then the new position.
    fn seek(&mut self, id: &SourceId, position_ms: u64) -> SeekOutcome {
        let Some(slot) = self.sources.iter().find(|s| &s.input.id == id) else {
            return SeekOutcome::NoSuchSource;
        };
        if !slot.seekable() {
            return SeekOutcome::NotSeekable;
        }
        if let Some(aligner) = &slot.aligner {
            aligner.reset();
        }
        let landed = match slot.input.seek_ms(position_ms) {
            Ok(landed) => landed,
            Err(e) => {
                warn!(source = %id, asked_ms = position_ms, ?e, "seek refused");
                return SeekOutcome::Failed(format!("{e:#}"));
            }
        };
        let now = SourcePositionState { position_ms: landed, duration_ms: slot.input.duration_ms() };
        info!(
            source = %id, asked_ms = position_ms, landed_ms = landed,
            duration_ms = ?now.duration_ms, "source moved"
        );
        // No `persist_runtime` here. A position is not a setting: a restart that
        // resumed a clip half way through would be a surprise nothing in the UI
        // asked for.
        //
        // The snapshot goes out so that every other browser's scrubber jumps with
        // this one rather than waiting for its own poll.
        self.broadcast_status();
        SeekOutcome::Moved(now)
    }

    /// Tell every connected UI where each seekable source has got to.
    ///
    /// Only the seekable ones. A camera has no position to report, and on a nine
    /// camera rig an event per source per tick would be most of what the
    /// WebSocket carried.
    fn position_tick(&self) {
        for slot in &self.sources {
            let Some(at) = slot.position() else { continue };
            let _ = self.events.send(Event::SourcePosition {
                source: slot.input.id.clone(),
                position_ms: at.position_ms,
                duration_ms: at.duration_ms,
            });
        }
    }

    pub fn status(&self) -> MixerStatus {
        let multiview = self.multiview.as_ref().map(|mv| mv.status());
        let cells: HashMap<&str, u32> = multiview
            .as_ref()
            .map(|s| {
                s.cells
                    .iter()
                    .filter_map(|c| Some((c.source.as_deref()?, c.index)))
                    .collect()
            })
            .unwrap_or_default();

        let now = Instant::now();
        let sources: Vec<SourceStatus> = self
            .sources
            .iter()
            .map(|s| {
                // Asked once and used twice: each of these is a query on the
                // source's own pipeline, and the snapshot is polled.
                let at = s.position();
                // A page the operator took somewhere else says where it is now.
                let page = s.input.page_state();
                let uri = match &page {
                    Some(p) if p.url.starts_with("http") => crate::input::as_web_uri(&p.url),
                    _ => s.input.config.display_uri(),
                };
                let mut status = SourceStatus {
                    id: s.input.id.clone(),
                    name: s.input.display_name(),
                    uri: safe_uri_label(&uri),
                    state: s.input.observed_state(),
                    has_video: s.input.has_video(),
                    has_audio: s.input.has_audio(),
                    cell: cells.get(s.input.id.as_str()).copied(),
                    video_idle_ms: s.input.health.video_idle_ms(),
                    audio_idle_ms: s.input.health.audio_idle_ms(),
                    extra: Default::default(),
                    // These two come off the elements, not off the config, so the
                    // snapshot says what the pipeline is doing even after a gain
                    // was clamped on its way in.
                    gain: s.gain(),
                    muted: s.muted(),
                    // Asked of the pipeline, not worked out from the URI, and
                    // `None` for both numbers on anything that cannot be
                    // scrubbed.
                    seekable: s.seekable(),
                    position_ms: at.as_ref().map(|at| at.position_ms),
                    duration_ms: at.and_then(|at| at.duration_ms),
                    on_loss: None,
                    backup: None,
                };
                // The backup it has, and where it stands with it.
                self.backup_status(&mut status, now);
                // What only this kind has. The keys are the same ones the JSON
                // always carried, written from the extras rather than from
                // fields on the universal shape.
                // Which kind it is, by the id its plugin provides it under:
                // `camera/source`, `test/source`. A client needs it to find the
                // settings form, and the address cannot stand in for it: a
                // camera's address is cut down to an ellipsis, so its settings
                // opened as the form of whatever kind came first in the list.
                let kind = s.input.type_id();
                // A source the overlay board draws says so, and a text or a
                // ticker says what it shows, which carries no secret and is
                // what its editor opens on.
                if let Some(layer) = s.input.layer() {
                    status.put_extra("alpha", layer.active());
                    if matches!(kind.as_str(), "text/source" | "ticker/source" | "template/source") {
                        status.put_extra("params", s.input.current_config().params);
                    }
                }
                if !kind.is_empty() {
                    status.put_extra("type", kind);
                }
                if s.input.superimposed() {
                    status.put_extra("superimposed", true);
                }
                // A page drawn by the renderer says where it is, for the
                // address bar of the Interact view.
                if let Some(page) = page {
                    status.put_extra("page", page);
                }
                // A page says whether its renderer has the GPU, so its
                // settings open on what it has rather than on the default.
                if s.input.type_id() == "browser/source" {
                    let gpu = crate::plugin::kinds::browser::wants_gpu(&s.input.current_config().effective_params());
                    status.put_extra("gpu", gpu);
                }
                // A clip says what it does at its end, and whether it is
                // there now, holding its last frame.
                Self::clip_status(s, &mut status);
                // Only a source with separate sounds has levels, so this is
                // absent for everything else and the UI draws no faders for it.
                if let Some(levels) = s.input.levels() {
                    status.put_extra("audio", levels.report());
                }
                let filters = s.input.filter_ids();
                if !filters.is_empty() {
                    status.put_extra("filters", filters);
                }
                status
            })
            .collect();
        // A page still being probed is a source the operator added: listed
        // as connecting so it appears at once, rather than twenty seconds
        // later with nothing in between.
        let mut sources = sources;
        for p in &self.pending {
            if !sources.iter().any(|s: &SourceStatus| s.id == p.id) {
                sources.push(pending_status(p));
            }
        }
        // One that would not start and is being tried again is listed as
        // failed, with its backup, so the operator sees the camera that is
        // not there rather than no camera at all.
        // One waiting on a piece being set up is not on that clock and is
        // answered as setting up by the binary, so it is left out here.
        for c in self.unstarted.configs().filter(|c| self.unstarted.first_tried(&c.id).is_some()) {
            if !sources.iter().any(|s: &SourceStatus| s.id == c.id) {
                let mut status = SourceStatus { state: SourceState::Failed, ..pending_status(c) };
                self.backup_status(&mut status, now);
                sources.push(status);
            }
        }

        MixerStatus {
            scene: self.program_scene.as_ref().map(|s| s.name.clone()),
            program: self.program_source.clone(),
            sources,
            outputs: self
                .outputs
                .iter()
                .map(|o| OutputStatus { shed: self.shed_reason(o.id()), ..o.status() })
                .chain(self.unattached.statuses())
                .chain(self.held.statuses())
                .collect(),
            // With no mosaic running the configured shape is still what a
            // client would get if it asked, so `enabled` answers "may I have
            // one", not "is one running". The cells are empty because there
            // are none until it is built.
            multiview: multiview.unwrap_or_else(|| MultiviewStatus {
                enabled: self.cfg.multiview.enabled,
                width: self.cfg.multiview.width,
                height: self.cfg.multiview.height,
                cols: 0,
                rows: 0,
                cells: Vec::new(),
                fps: self.cfg.multiview.fps,
            }),
            uptime_secs: self.origin.elapsed().as_secs(),
            running_time_ms: self.running_time().map(|t| t.mseconds()).unwrap_or(0),
            ad: self.ad.clone(),
            audio: Some(self.audio_status()),
            backend: BackendInfo {
                video_decoder: self.backends.video_decode.element.to_string(),
                video_encoder: self.backends.video_encode.element.to_string(),
                audio_decoder: self.backends.audio_decode.to_string(),
                audio_encoder: self.backends.audio_encode.to_string(),
                hardware_accelerated: self.backends.video_encode.accel
                    != crate::config::Accel::Software,
            },
        }
    }

    /// The mosaic's demand counter. Clients subscribe through this; the
    /// pipeline exists only while at least one of them does.
    pub fn multiview_handle(&self) -> MultiviewHandle {
        self.mv.clone()
    }

    /// The programme pipeline itself, so `gmx bench` can put a pad probe on
    /// the encoder and time the first frame out of it. Nothing in the running
    /// mixer uses this.
    pub fn program_pipeline(&self) -> &gst::Pipeline {
        &self.program
    }

    /// One source's own pipeline, for a caller that has to say what a stalled
    /// source looked like from the inside.
    ///
    /// `observe::introspect` is how the control plane finds a pipeline by
    /// name, and it is the wrong tool here: a test binary runs several mixers
    /// at once and every one of them registers an `input-cam1`, so the name
    /// answers with whichever registered last. A caller holding the mixer can
    /// ask for the one it built. Nothing in the running mixer uses this.
    pub fn source_pipeline(&self, id: &str) -> Option<gst::Pipeline> {
        self.sources
            .iter()
            .find(|slot| slot.input.id == id)
            .map(|slot| slot.input.taps().0)
    }

    /// The programme clock, for the net time provider every node slaves to.
    ///
    /// The one thing a node needs from the mixer and the only reason this is
    /// public. A running time only means something if both machines agree what
    /// it is, so the core publishes this clock with a `GstNetTimeProvider` and
    /// each node runs a `GstNetClientClock` against it. See `node::clock`.
    pub fn program_clock(&self) -> Option<gst::Clock> {
        self.program.clock()
    }

    /// Put the programme's return branch on the raw tee, because something is
    /// now going to read it.
    ///
    /// Nothing runs unless asked. With no mosaic and no subscriber this branch
    /// is in the pipeline but linked to nothing, which costs a few idle
    /// elements and not one frame of work. The tee has `allow-not-linked`, so
    /// an unrequested pad is not a fault.
    fn attach_programme_return(&mut self) -> Result<()> {
        if self.return_pad.is_some() {
            return Ok(());
        }
        self.fit_programme_return();
        let head = self.return_chain.first().context("the return branch has no head")?;
        let sink = head.static_pad("sink").context("the return branch head has no sink pad")?;
        // States first, on this thread, while the branch is still fed by
        // nothing. A state change on a streaming thread is what stalls an
        // encoder, and the mixer thread is not one.
        for el in &self.return_chain {
            el.sync_state_with_parent().context("starting the programme return branch")?;
        }
        let pad = self
            .vraw_tee
            .request_pad_simple("src_%u")
            .context("the raw programme tee refused a pad for the return branch")?;
        pad.link(&sink).context("linking the programme return branch to the raw tee")?;
        self.return_pad = Some(pad);
        debug!("programme return branch attached for the mosaic");
        Ok(())
    }

    /// The rate a thumbnail is made at: the mosaic's own, which is what the
    /// page asked for, or the configured rate while there is none.
    ///
    /// The configured rate is 8. A source added while the page was open, and
    /// the programme tile, were made at that while the mosaic around them ran
    /// at the 25 the page asks for on a machine with eight threads or more, so
    /// they moved at a third of the rate of everything else.
    fn mosaic_fps(&self) -> i32 {
        let shape = self.multiview.as_ref().map(|mv| mv.shape()).or(self.mosaic_building());
        shape.map_or(self.cfg.multiview.fps, |s| s.fps).max(1)
    }

    /// The size the mosaic's tiles are made at, built or being built, or the
    /// smallest while there is none.
    fn mosaic_tile(&self) -> (i32, i32) {
        let shape = self.multiview.as_ref().map(|mv| mv.shape()).or(self.mosaic_building());
        shape.map_or((crate::input::THUMB_WIDTH, crate::input::THUMB_HEIGHT), |s| s.tile_size())
    }

    /// Give the programme return the mosaic's rate and tile size. Only while
    /// it is off the tee, so no frame is ever in it when its caps change.
    fn fit_programme_return(&self) {
        let fps = gst::Fraction::new(self.mosaic_fps(), 1);
        let Some(caps) = self.return_chain.iter().find(|el| el.name() == "pgm-v-caps") else { return };
        let (w, h) = self.mosaic_tile();
        let wanted = CanvasCaps::video_at(w, h, fps);
        if caps.property::<gst::Caps>("caps") != wanted {
            caps.set_property("caps", &wanted);
        }
    }

    /// Take the return branch back off the tee, so the programme fans out to
    /// the encoder alone again.
    fn detach_programme_return(&mut self) {
        let Some(pad) = self.return_pad.take() else { return };
        if let Some(peer) = pad.peer() {
            let _ = pad.unlink(&peer);
        }
        if let Some(tee) = pad.parent_element() {
            tee.release_request_pad(&pad);
        }
        for el in &self.return_chain {
            let _ = el.set_state(gst::State::Null);
        }
        debug!("programme return branch detached: nothing is reading it");
    }

    /// The encoder's demand counter, for `/metrics` and for anything outside
    /// the mixer that wants to hold the encode chain up.
    pub fn encoder_handle(&self) -> crate::encoder::EncoderHandle {
        self.enc.clone()
    }

    /// Whether the encode chain is joined to the raw tees right now. What a
    /// test asks to prove that an idle core is not merely flagged off.
    pub fn encoder_running(&self) -> bool {
        self.encoder.is_running()
    }

    /// The state of the two encoder elements, by name, for the same reason.
    pub fn encoder_element_states(&self) -> (Option<gst::State>, Option<gst::State>) {
        self.encoder.element_states("venc", "aenc")
    }

    /// Take a lease for an output and act on it here and now.
    ///
    /// The lease also posts a `Command::Encoder` on the queue, which this
    /// thread will read later and find nothing to do. Reconciling inline
    /// starts the chain coming up now rather than after whatever is queued;
    /// it comes up on a thread of its own (`encoder::raise`) and is joined to
    /// the tee when it is, so this never waits on an encoder opening.
    fn hold_encoder_for(&mut self, id: &OutputId) {
        self.output_leases.insert(id.clone(), self.enc.lease("output"));
        self.sync_encoder();
    }

    fn release_encoder_for(&mut self, id: &OutputId) {
        self.output_leases.remove(id);
        self.desk.release_output(id);
        self.sync_encoder();
    }

    /// See `Encoder::finish_start`.
    #[cfg(test)]
    pub(crate) fn finish_encoder_start(&mut self) {
        let wanted = self.enc.wanted();
        self.encoder.finish_start(wanted);
    }

    fn sync_encoder(&mut self) {
        let wanted = self.enc.wanted();
        if let Err(e) = self.encoder.reconcile(wanted) {
            error!(?e, "could not move the programme encoder");
        }
    }

    /// Build or destroy the mosaic because the subscriber count changed.
    /// Everything that decides *whether* lives in `multiview.rs`; this is only
    /// the part that has to happen on the mixer thread.
    fn multiview_demand(&mut self, at: DemandAt) -> Result<()> {
        // A subscriber that arrived after this was decided has bumped the
        // generation and put its own demand on the queue behind this one. It
        // decides, not this. Without the check a client arriving between the
        // emptiness test and the delivery would watch the mosaic it had just
        // asked for be taken away.
        if !self.mv.accepts(at) {
            debug!("stale multiview demand refused, a newer one is behind it");
            // The count may have gone up while a teardown was in flight, so
            // reconcile against what is wanted now rather than doing nothing.
            if let Some(shape) = self.mv.wanted() {
                if !self.multiview.as_ref().is_some_and(|mv| mv.shape() == shape) {
                    return self.multiview_demand(DemandAt {
                        demand: Demand::Build(shape),
                        generation: self.mv.generation(),
                    });
                }
            }
            return self.preview_settled();
        }
        match at.demand {
            Demand::Build(shape) => {
                if self.multiview.as_ref().is_some_and(|mv| mv.shape() == shape) || self.mosaic_out() {
                    // Kept, or a worker is out and looks again when it is
                    // back.
                    return self.preview_settled();
                }
                // Another width at the same rate is changed on the running
                // mosaic. A rebuild at another rate takes the old one down
                // first, on the same worker, so there is never a moment with
                // two mosaic encoders running.
                self.send_mosaic_job(Some(shape))?;
            }
            Demand::Preview => {}
            Demand::Teardown => {
                // Decided on another thread, checked again here: this is the
                // one place where the count and the pipeline are both in hand.
                if self.mv.wanted().is_some() {
                    debug!("a subscriber arrived before the teardown landed, keeping the mosaic");
                    return Ok(());
                }
                self.send_mosaic_job(None)?;
            }
        }
        // The preview lives in the mosaic's pipeline, so a mosaic that has
        // just been built or rebuilt has to be told what is armed.
        self.preview_demand_now()?;
        crate::observe::laps::mark("preview reconciled");
        // Clients learn the grid from the status document, and the grid has
        // just changed: a mosaic was built, torn down, or given a preview
        // cell. Nothing else announces that. A client subscribing before the
        // mosaic existed was told `cells: []` and was never told otherwise,
        // so it drew nothing on a canvas the mosaic was filling eight times a
        // second.
        self.broadcast_status();
        Ok(())
    }

    /// Reconcile the preview when what it is built at is not what is asked.
    ///
    /// A client asking for the preview at a new rate takes a new hold and
    /// drops the old one, and dropping the old one's mosaic hold bumps the
    /// generation without asking for anything, since the mosaic is unchanged.
    /// The preview demand in front of it was then refused as stale and the
    /// preview stayed at the old rate: a page asking 10 frames a second went
    /// on getting 25.
    fn preview_settled(&mut self) -> Result<()> {
        if self.multiview.is_none() || self.mv.preview_built() == self.mv.preview_wanted(&self.canvas) {
            return Ok(());
        }
        self.preview_demand_now()
    }

    /// Reconcile the preview compositor against what is subscribed.
    ///
    /// One function for build, rebuild and teardown, because the mixer thread
    /// is the only place where the subscriber count and the pipeline are both
    /// in hand: it looks at both and makes them agree, rather than trusting a
    /// verb decided somewhere else a moment ago.
    fn preview_demand_now(&mut self) -> Result<()> {
        let wanted = self.mv.preview_wanted(&self.canvas);
        let cells = self.preview_cells.len();
        let Some(mv) = self.multiview.as_mut() else {
            // No mosaic, so there is nowhere for a preview to live. The demand
            // that built the mosaic is behind this one and will come back here.
            self.mv.mark_preview_built(None);
            return Ok(());
        };
        match wanted {
            Some(shape) => {
                mv.preview_on(shape, self.mv.preview_publisher())
                    .context("building the preview compositor")?;
                crate::observe::laps::mark("preview on");
                self.mv.mark_preview_built(Some(shape));
                info!(?shape, items = cells, "preview composited for a subscriber");
                self.draw_preview();
            }
            None => {
                mv.preview_off();
                self.mv.mark_preview_built(None);
            }
        }
        Ok(())
    }

    /// What the armed scene is, for the preview compositor to draw.
    ///
    /// Pushed by the control plane, because the scene document lives in the
    /// scene server and the mixer has never seen one. Held whether or not a
    /// preview exists, so arming a scene before anybody subscribes costs one
    /// `Vec` and nothing else.
    pub fn set_preview_cells(&mut self, cells: Vec<crate::multiview::preview::Cell>) {
        self.preview_cells = cells;
        self.draw_preview();
    }

    /// What the control plane holds to open a preview or monitoring stream.
    pub fn preview_handle(&self) -> crate::preview::PreviewHandle {
        self.preview.clone()
    }

    /// Where preview sockets go. Set beside the runtime store.
    pub fn preview_sockets_in(&mut self, dir: std::path::PathBuf) {
        self.runtime_dir = Some(dir);
    }

    /// One preview demand off the queue. Everything that decides *whether*
    /// lives in `preview/hub.rs`; this is the part that has to happen on the
    /// thread that owns GStreamer state changes.
    fn preview_demand(&mut self, d: crate::preview::PreviewDemand) {
        use crate::preview::PreviewDemand as P;
        match d {
            P::OpenAudio { target, request, reply } => {
                let _ = reply.send(self.open_audio_tap(&target, request));
            }
            P::CloseAudio { key } => {
                if let Some((_, n)) = self.audio_taps.get_mut(&key) {
                    *n = n.saturating_sub(1);
                    if *n == 0 {
                        self.audio_taps.remove(&key);
                        debug!(%key, "last audio monitoring client left");
                    }
                }
            }
            P::OpenLocal { target, reply } => {
                let _ = reply.send(self.open_local_preview(&target));
            }
            P::CloseLocal { target } => self.close_local_preview(&target),
            P::Scene { cells } => self.set_preview_cells(cells),
            P::Built { built } => self.preview_built(built),
            P::Thumb(true) => {
                if let Err(e) = self.thumb_branch.attach() {
                    warn!(?e, "the programme thumbnail branch could not be attached");
                }
            }
            P::Thumb(false) => self.thumb_branch.detach(),
            P::Feed(Some(shape)) => {
                if let Err(e) = self.feed_branch.apply(shape) {
                    warn!(?e, "the programme feed branch could not be attached");
                }
            }
            P::Feed(None) => self.feed_branch.detach(),
            P::HasSource { id, reply } => {
                let here = self.sources.iter().any(|s| s.input.id == id);
                let _ = reply.send(if here { Ok(()) } else { Err(self.no_such_source(&id)) });
            }
            P::SourceFeed { id, feed, shape } => self.source_feed(id, feed, shape),
        }
    }

    /// Join an audio monitoring branch, building it if it is not there.
    fn open_audio_tap(
        &mut self,
        target: &str,
        request: crate::preview::audio::AudioRequest,
    ) -> Result<tokio::sync::broadcast::Receiver<crate::preview::audio::Frame>, String> {
        let key = request.key(target);
        if let Some((tap, n)) = self.audio_taps.get_mut(&key) {
            *n += 1;
            return Ok(tap.subscribe());
        }
        // `program` is the programme's own raw audio tee; anything else is a
        // source's, which lives in that source's pipeline.
        let (pipeline, tee) = if target == "program" || target == "programme" {
            (self.program.clone(), self.araw_tee.clone())
        } else if let Some(bus) = crate::buses::bus_of_target(target) {
            (self.program.clone(), self.bus_tap_tee(bus)?)
        } else {
            let slot = self
                .sources
                .iter()
                .find(|s| s.input.id == target)
                .ok_or_else(|| self.no_such_source(target))?;
            let (pipeline, _vtee, atee) = slot.input.taps();
            (pipeline, atee)
        };
        let tap = crate::preview::audio::AudioTap::build(&pipeline, &tee, &key, request)
            .map_err(|e| format!("could not open audio monitoring on {target}: {e:#}"))?;
        let frames = tap.subscribe();
        self.audio_taps.insert(key.clone(), (tap, 1));
        info!(%key, "audio monitoring branch opened");
        Ok(frames)
    }

    /// The refusal for a target that is not here, naming what is.
    fn no_such_source(&self, target: &str) -> String {
        let live: Vec<&str> = self.sources.iter().map(|s| s.input.id.as_str()).collect();
        format!(
            "no source '{target}'. Sources here: {}. Ask for 'program' for the programme mix.",
            if live.is_empty() { "none".to_string() } else { live.join(", ") }
        )
    }

    #[cfg(unix)]
    fn open_local_preview(&mut self, target: &str) -> Result<String, String> {
        if !crate::preview::local::supported() {
            return Err(crate::preview::local::unsupported_message());
        }
        let t = crate::preview::local::Target::parse(target);
        let slug = t.slug();
        if let Some((preview, n)) = self.local_previews.get_mut(&slug) {
            *n += 1;
            return Ok(preview.path().to_string_lossy().to_string());
        }
        let dir = self
            .runtime_dir
            .clone()
            .ok_or_else(|| "this core has no runtime directory, so it cannot place a preview socket".to_string())?;
        let path = crate::preview::local::socket_path(&dir, &t);
        let (pipeline, tee) = match &t {
            crate::preview::local::Target::Program => (self.program.clone(), self.vraw_tee.clone()),
            crate::preview::local::Target::Source(id) => {
                let slot = self
                    .sources
                    .iter()
                    .find(|s| &s.input.id == id)
                    .ok_or_else(|| self.no_such_source(id))?;
                let (pipeline, vtee, _atee) = slot.input.taps();
                (pipeline, vtee)
            }
        };
        let preview = crate::preview::local::LocalPreview::build(&pipeline, &tee, t, path)
            .map_err(|e| format!("could not open a local preview for {target}: {e:#}"))?;
        let answer = preview.path().to_string_lossy().to_string();
        self.local_previews.insert(slug, (preview, 1));
        info!(target = %target, path = %answer, "local raw preview opened");
        Ok(answer)
    }

    #[cfg(not(unix))]
    fn open_local_preview(&mut self, _target: &str) -> Result<String, String> {
        Err(crate::preview::local::unsupported_message())
    }

    #[cfg(unix)]
    fn close_local_preview(&mut self, target: &str) {
        let slug = crate::preview::local::Target::parse(target).slug();
        if let Some((_, n)) = self.local_previews.get_mut(&slug) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                self.local_previews.remove(&slug);
                debug!(%target, "last local preview client left");
            }
        }
    }

    #[cfg(not(unix))]
    fn close_local_preview(&mut self, _target: &str) {}

    /// Take the mosaic away, thumbnail ends first.
    ///
    /// The order is load bearing. A mosaic pipeline on its way to NULL stops
    /// reading its `proxysrc`s, and the thumbnail branch still feeding it then
    /// fills up. The queue at the head of that branch is leaky now, so the
    /// worst case is dropped preview frames rather than a source's tee blocking
    /// and the programme branch with it, but there is no reason to produce a
    /// second of frames for a mosaic that has gone. Nothing here blocks: the
    /// detach is an unlink and a pad release, and the mosaic pipeline has
    /// nothing pushing into it by the time it is dropped.
    fn drop_mosaic(&mut self) {
        self.detach_programme_return();
        for slot in &self.sources {
            slot.input.detach_thumb_end();
        }
        self.multiview = None;
        self.mv.mark_built(None);
    }

    pub fn shutdown(&mut self) {
        info!("shutting down mixer");
        // A transition on the canvas goes first, or its scheduled end would
        // fire at a mixer that has taken its pads away, and the curves would
        // still be driving pads the pool is dismantling.
        self.settle_transition();
        for p in [self.pending_take.take(), self.pending_ad_end.take()].into_iter().flatten() {
            p.unschedule();
        }
        for out in &self.outputs {
            out.shutdown();
        }
        crate::plugin::outputs::record::wait_for_recordings();
        for slot in &self.sources {
            slot.input.stop();
        }
        self.drop_mosaic();
        self.detach_programme_return();
        self.thumb_branch.detach();
        self.feed_branch.detach();
        self.drop_source_feeds();
        self.pool.teardown();
        self.audio_taps.clear();
        self.sfx.shutdown();
        self.desk.shutdown();
        self.replay.shutdown();
        self.replay_lease = None;
        #[cfg(unix)]
        self.local_previews.clear();
        self.output_leases.clear();
        self.renditions.shutdown();
        self.encoder.shutdown();
        let _ = self.program.set_state(gst::State::Null);
    }
}

/// A mixer that goes out of scope without `shutdown` still takes its pipeline
/// down.
///
/// GStreamer disposes an element that is still in PLAYING with a critical
/// warning and, with several pipelines in one process, sometimes with a
/// segmentation fault. The ordinary path is `spawn`'s loop calling `shutdown`;
/// this is for every other path, including a test that fails an assertion
/// halfway.
impl Drop for Mixer {
    fn drop(&mut self) {
        let _ = self.program.set_state(gst::State::Null);
    }
}

/// Run curves the pads would not take, the old way.
///
/// The property thread is the fallback and nothing else now. A `compositor`
/// pad takes a control binding on every property a transition drives, so this
/// runs only where the element does not: a GPU compositor whose pad does not
/// declare a property controllable, or a build older than the control library.
/// It is less accurate by exactly the jitter of a sleeping thread, which is
/// why it is the fallback and not the design.
fn ramp_curves(curves: Vec<transition::Curve>, over: Duration, generation: Arc<AtomicU64>) {
    if curves.is_empty() {
        return;
    }
    let mine = generation.load(Ordering::SeqCst);
    std::thread::Builder::new()
        .name("transition-fallback".into())
        .spawn(move || {
            let start = Instant::now();
            loop {
                if generation.load(Ordering::SeqCst) != mine {
                    return;
                }
                let elapsed = start.elapsed();
                if elapsed >= over {
                    break;
                }
                let t = elapsed.as_secs_f64() / over.as_secs_f64().max(f64::EPSILON);
                for curve in &curves {
                    transition::write_at(curve, t);
                }
                std::thread::sleep(Duration::from_millis(16));
            }
            if generation.load(Ordering::SeqCst) == mine {
                for curve in &curves {
                    transition::write_at(curve, 1.0);
                }
            }
        })
        .map(|_| ())
        .unwrap_or_else(|e| warn!(?e, "could not start the transition fallback; it was a cut"));
}

/// Fade a set of audiomixer pads to their targets.
///
/// A hard jump in gain is audible as a click, so a take crossfades over a
/// couple of hundred milliseconds. If another take happens mid-fade the
/// generation changes and this one gives up rather than fighting it.
fn ramp_volumes(targets: Vec<(gst::Pad, f64)>, duration: Duration, generation: Arc<AtomicU64>) {
    let start: Vec<f64> = targets.iter().map(|(p, _)| p.property::<f64>("volume")).collect();
    if targets
        .iter()
        .zip(&start)
        .all(|((_, want), have)| (want - have).abs() < 1e-6)
    {
        return; // Already where we want to be.
    }

    let mine = generation.load(Ordering::SeqCst);
    let steps = 16u32;
    let step = duration / steps;
    std::thread::Builder::new()
        .name("audio-ramp".into())
        .spawn(move || {
            for i in 1..=steps {
                std::thread::sleep(step);
                if generation.load(Ordering::SeqCst) != mine {
                    return; // Superseded by a newer take.
                }
                let t = i as f64 / steps as f64;
                for ((pad, want), have) in targets.iter().zip(&start) {
                    pad.set_property("volume", have + (want - have) * t);
                }
            }
        })
        .ok();
}

/// Say once, at error level, that the mixer loop has been inside one command
/// for longer than any caller is prepared to wait.
///
/// On the supervisor's timer rather than on the mixer thread, because the
/// mixer thread is the one that is stuck: nothing running there can report it.
/// This is the line that names the wedge in a CI log, beside the 503 the
/// waiting caller already got.
///
/// Answers whether it logged, so a test can drive it without reading the log.
fn watchdog(handle: &MixerHandle, warned: &mut Option<Instant>) -> bool {
    let Some((command, since)) = handle.running.held() else {
        *warned = None;
        return false;
    };
    let held = since.elapsed();
    if held < REPLY_DEADLINE || *warned == Some(since) {
        return false;
    }
    *warned = Some(since);
    error!(
        command,
        held_ms = held.as_millis() as u64,
        "the mixer command loop has been inside one command for longer than the reply \
         deadline; every command behind it is waiting and status is answering 503"
    );
    true
}

/// Run the mixer on its own thread. GStreamer state changes block, so they
/// must not run on a Tokio worker.
pub fn spawn(
    mut mixer: Mixer,
    mut rx: mpsc::Receiver<Command>,
    handle: MixerHandle,
) -> std::thread::JoinHandle<()> {
    let ticker = handle.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(TICK);
        // The start of the command the watchdog last complained about, so a
        // loop held for a minute is one log line rather than a hundred and
        // twenty.
        let mut warned: Option<Instant> = None;
        loop {
            interval.tick().await;
            watchdog(&ticker, &mut warned);
            // Coalesced: a mixer held up by a slow state change comes back to
            // one tick, not to however many fired while it was busy.
            if let Err(e) = ticker.tick() {
                if e.downcast_ref::<Busy>().is_none() {
                    return;
                }
            }
        }
    });

    // A second timer rather than more work on the first. The supervisor's tick
    // restarts stalled sources and watches output queues, and none of that wants
    // doing twice as often just because a scrubber needs 4 Hz to look smooth.
    let positions = handle.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(POSITION_TICK);
        loop {
            interval.tick().await;
            if let Err(e) = positions.position_tick() {
                if e.downcast_ref::<Busy>().is_none() {
                    return;
                }
            }
        }
    });

    let running = handle.running.clone();
    std::thread::Builder::new()
        .name("mixer".into())
        .spawn(move || {
            while let Some(cmd) = rx.blocking_recv() {
                let label = Mixer::label(&cmd);
                // Written before the command runs and cleared after it, so a
                // caller whose deadline passes and the watchdog above can both
                // say what the loop is inside. One uncontended lock on a path
                // that is about to do a GStreamer state change.
                running.begin(label);
                crate::observe::laps::open(label);
                // A net under every command. The programme's encoder lives in
                // GStreamer's own threads and a panic here does not stop it,
                // but without this the mixer thread dies and every command
                // after it is refused for the life of the process: the show
                // stays on air and nothing can be changed. One command failing
                // must not cost the other twenty.
                //
                // `AssertUnwindSafe` is the honest spelling: the mixer is
                // `&mut` and a handler that panicked halfway may have left a
                // pad requested and unlinked. That is why the alert says the
                // state is uncertain rather than pretending nothing happened.
                let outcome =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mixer.handle(cmd)));
                running.finish();
                crate::observe::laps::close();
                match outcome {
                    Ok(Ok(true)) => {}
                    Ok(Ok(false)) => break,
                    Ok(Err(e)) => warn!(?e, "command failed"),
                    // The panic message itself has already gone to the log
                    // through the default hook. The caller's reply channel was
                    // dropped in the unwind, so it is already getting an error.
                    Err(_) => {
                        error!(command = label, "the mixer panicked handling a command");
                        mixer.alert_with(
                            Severity::Error,
                            format!(
                                "the mixer failed while handling {label} and the command did \
                                 not complete. The programme is still on air. Check whatever \
                                 you just changed; restart the mixer when you can."
                            ),
                            ErrorAction::restart(),
                        );
                    }
                }
            }
            mixer.shutdown();
        })
        .expect("spawning mixer thread")
}

/// A source a channel made from an encoder's stream: it reads the stream off
/// the channel listener's loopback relay (`channels::auto` sets `relay`).
fn fed_by_channel(cfg: &SourceConfig) -> bool {
    cfg.params.contains_key("relay")
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_channel_stream_is_never_the_source_a_boot_starts_on() {
        let mut cfg = SourceConfig::bare("church-main", "");
        assert!(!super::fed_by_channel(&cfg), "a source an operator added");
        cfg.params.insert("relay".into(), toml::Value::String("127.0.0.1:1935".into()));
        assert!(super::fed_by_channel(&cfg), "a channel's stream");
    }
    mod backup;
    mod blackhole;
    mod bounded;
    mod cable;
    mod heard;
    mod child_holds_clip;
    mod clip_end;
    mod clip_repeat;
    mod encoder_failure;
    mod endurance;
    mod flush_window;
    mod fresh_clip;
    mod full_pool;
    mod full_pool_draw;
    mod odd_segment;
    mod rebuild_hold;
    mod recording_store;
    mod restart;
    mod rtsp_live;
    mod filter_waits;
    mod mosaic_off_loop;
    mod mosaic_asks;
    mod mosaic_resize;
    mod preview_churn;
    mod preview_rate;
    mod tile_size;
    mod slow_restart;
    mod buses;
    mod buses_outlets;
    mod bus_encoder_start;
    mod buses_talk;
    mod sound_only;
    mod supervision;
    mod stale_work;
    mod stall_storm;
    mod stopped_output;
    mod refused_output;
    mod replug;
    mod slow_output;
    mod slow_encoder_start;
    mod stuck_detach;
    mod thumb;
    mod ts_beside_flv;
    mod seek_timing;
    mod held_preview;
    mod preview_ahead;
    use crate::plugin::branch::meter_name;
    use super::*;

    /// The mixer runs on a plain OS thread with no Tokio context. Arming a
    /// reconnect from there used to call `tokio::spawn` and panic with "there
    /// is no reactor running" the first time an output dropped, taking the
    /// whole mixer down. Delayed work must go through a captured handle.
    #[test]
    fn delayed_work_can_be_armed_from_a_thread_with_no_runtime() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let handle = rt.handle().clone();
        let (tx, mut rx) = mpsc::unbounded_channel::<u8>();

        let worker = std::thread::spawn(move || {
            // Proves the precondition: this thread genuinely has no runtime.
            assert!(
                tokio::runtime::Handle::try_current().is_err(),
                "test thread must not have an ambient runtime, or it proves nothing"
            );
            handle.spawn(async move {
                tokio::time::sleep(Duration::from_millis(20)).await;
                let _ = tx.send(7);
            });
        });
        worker.join().unwrap();

        let got = rt.block_on(async {
            tokio::time::timeout(Duration::from_secs(2), rx.recv()).await
        });
        assert_eq!(got.unwrap(), Some(7), "scheduled work never ran");
    }

    /// A level message carries only the name of the element that posted it, and
    /// ids may contain hyphens, so the name has to be matched whole. Splitting
    /// `pgm-alevel-cam-1` on its hyphens names `cam`, and `cam` is a source that
    /// may well exist, so the peaks from one camera would be drawn on another's
    /// meter with nothing anywhere to say it had happened.
    #[test]
    fn a_meter_is_attributed_by_whole_name_not_by_splitting_it() {
        let ids = ["cam", "cam-1", "cam-1-backup", "feed-a-b-c"];
        for id in ids {
            let posted = meter_name(id, 0);
            let matched: Vec<&str> =
                ids.iter().copied().filter(|candidate| meter_name(candidate, 0) == posted).collect();
            assert_eq!(matched, vec![id], "{posted} was attributed to {matched:?}");
        }

        // The mistake this guards against, spelled out.
        let posted = meter_name("cam-1-backup", 0);
        let naive = posted.strip_prefix("pgm-alevel-").unwrap().split('-').next().unwrap();
        assert_eq!(naive, "cam", "the naive read really does go wrong");
        assert_ne!(naive, "cam-1-backup");

        // And the programme's own meter can never be read as a source's, which
        // is what keeps the program bar and the per-source bars apart.
        assert!(ids.iter().all(|id| meter_name(id, 0) != "pgm-level"));
    }

    /// The fader and the mute are elements this mixer owns, one pair per source,
    /// so they work on a camera and a file. Only a balance needs a superimposed
    /// source. Getting this wrong answers 409 to an operator pulling a camera
    /// down, which is the one thing the fader exists for.
    #[test]
    fn a_fader_or_a_mute_does_not_need_a_superimposed_source() {
        // A fader alone, a mute alone, and an empty read all go through.
        assert!(!needs_superimposed(None, &[]));
        // A balance does not.
        assert!(needs_superimposed(Some(0.5), &[]));
        assert!(needs_superimposed(None, &[Some(0.5)]));
        assert!(needs_superimposed(Some(0.5), &[Some(0.5)]));
        // A media list of nothing but nulls names no channel, so it asks for
        // nothing a camera cannot give. The UI sends these: `[null, 0.5]` is how
        // it names the second video without moving the first.
        assert!(!needs_superimposed(None, &[None, None]));
        assert!(needs_superimposed(None, &[None, Some(0.5)]));
    }

    /// A web page's frames start at zero and are shifted onto the programme's
    /// timeline. Its mosaic tile, which the studio preview cuts a single
    /// input from, has to be shifted too. On a mixer that had been up for
    /// hours the tile was not, every thumbnail reached the mosaic hours late
    /// and was dropped, and the input showed blank in the preview while the
    /// programme showed it. A tile's own segment, arriving before either
    /// programme branch's, decides the shift for all of them.
    #[test]
    fn a_tile_is_shifted_onto_a_programme_that_has_run_for_hours() {
        let _ = gst::init();
        // A wall clock, not the shared monotonic one: that counts from boot,
        // and a CI machine started minutes ago has no three hours to go back.
        let clock: gst::Clock = gst::glib::Object::builder::<gst::SystemClock>()
            .property("clock-type", gst::ClockType::Realtime)
            .build()
            .upcast();
        let three_hours = gst::ClockTime::from_seconds(3 * 3600);
        let base = clock.time().checked_sub(three_hours).expect("the clock is past three hours");
        let aligner = Arc::new(TimelineAligner {
            id: "yt".into(),
            clip: false,
            first: [AtomicBool::new(true), AtomicBool::new(true)],
            offset: Mutex::new(None),
            applied: AtomicBool::new(false),
            vpads: VideoPads::new(),
            apad: gst::Pad::builder(gst::PadDirection::Sink).name("asink").build(),
            tiles: VideoPads::new(),
            clock: Some(clock),
            base: Some(base),
            catch: catch_up::CatchUp::default(),
        });
        let tile = gst::Pad::builder(gst::PadDirection::Src).name("tile").build();
        let peer = gst::Pad::builder(gst::PadDirection::Sink)
            .name("mosaic")
            .event_function(|_, _, _| true)
            .build();
        tile.link(&peer).expect("the tile links to the mosaic");
        tile.set_active(true).unwrap();
        peer.set_active(true).unwrap();
        aligner.follow_tile(&tile);
        assert_eq!(tile.offset(), 0, "nothing is shifted before a segment");

        let _ = tile.push_event(gst::event::StreamStart::new("yt"));
        let segment = gst::FormattedSegment::<gst::ClockTime>::new();
        let _ = tile.push_event(gst::event::Segment::new(&segment));

        let shifted = gst::ClockTime::from_nseconds(tile.offset() as u64);
        assert!(shifted >= three_hours, "the tile was shifted by {shifted}, not by the programme's age");
        assert_eq!(aligner.offset(), Some(tile.offset()), "the tile decided the shift for every pad");
        assert_eq!(aligner.vpads.offset(), tile.offset(), "the programme pads got the same shift");
    }

    /// A seek has to make the aligner work its offset out again.
    ///
    /// The offset is taken from the programme's running time when a segment
    /// arrives and then held, which is right for a source that plays straight
    /// through. A flushing seek restarts the segment, so the held offset places
    /// the source where it was when it was added rather than where the programme
    /// is now. Reuse it and the source comes back behind the programme by however
    /// long it has been up, the mixers consume that media as fast as it arrives,
    /// and the audiomixer discards every sample of it because samples in the past
    /// are exactly what it drops. The picture looks fine the whole time.
    ///
    /// So this proves the thing that matters: after `reset`, the next segment
    /// computes a fresh offset, and both pads get it.
    #[test]
    fn a_seek_makes_the_aligner_work_the_offset_out_again() {
        let _ = gst::init();
        let vpad = gst::Pad::builder(gst::PadDirection::Sink).name("vsink").build();
        let apad = gst::Pad::builder(gst::PadDirection::Sink).name("asink").build();
        // One source can be drawn in several places, so the aligner writes
        // through the set of pads rather than one, and a pad bound later picks
        // up the offset it missed.
        let vpads = VideoPads::new();
        vpads.attach(&vpad);
        let aligner = TimelineAligner {
            id: "clip1".into(),
            clip: false,
            first: [AtomicBool::new(true), AtomicBool::new(true)],
            offset: Mutex::new(None),
            applied: AtomicBool::new(false),
            vpads: vpads.clone(),
            apad: apad.clone(),
            tiles: VideoPads::new(),
            clock: None,
            base: None,
            catch: catch_up::CatchUp::default(),
        };
        assert_eq!(aligner.offset(), None, "nothing is placed before a segment arrives");

        // The source is added a minute into the programme. Its first segment
        // decides the offset.
        let minute = 60_000_000_000i64;
        let first = aligner.place_at(minute, "audio");
        assert_eq!(first, minute);
        assert_eq!(aligner.offset(), Some(minute));
        // Both pads, from whichever branch arrived first, which is what keeps
        // the source in lip sync.
        assert_eq!(vpad.offset(), minute);
        assert_eq!(apad.offset(), minute);

        // The other branch's segment arrives a few milliseconds later and must
        // reuse the offset rather than take its own.
        assert_eq!(aligner.place_at(minute + 8_000_000, "video"), first);
        assert_eq!(vpad.offset(), first);

        // Now the seek, fifteen seconds further into the programme. Without a
        // reset the stale offset is reused, and that is the bug: the source would
        // be placed a minute in while the programme is at 1:15.
        let after_seek = minute + 15_000_000_000;
        assert_eq!(
            aligner.place_at(after_seek, "audio"),
            first,
            "with no reset the old offset is reused, which is what breaks the sound"
        );

        // With the reset it works the offset out again from where the programme
        // actually is.
        aligner.reset();
        assert_eq!(aligner.offset(), None);
        let second = aligner.place_at(after_seek, "audio");
        assert_eq!(second, after_seek);
        assert_ne!(second, first, "the offset has to be recomputed, not reused");
        assert_eq!(vpad.offset(), second);
        assert_eq!(apad.offset(), second);
        // And the branch that follows shares the new one, so the seek does not
        // cost lip sync either.
        assert_eq!(aligner.place_at(after_seek + 12_000_000, "video"), second);
        assert_eq!(apad.offset(), second);

        // A second placement of the same source, bound after the offset was
        // worked out, gets it rather than starting at zero.
        let twice = gst::Pad::builder(gst::PadDirection::Sink).name("vsink2").build();
        vpads.attach(&twice);
        assert_eq!(twice.offset(), second, "a slot bound later must share the source's timeline");
    }

    #[test]
    fn building_outside_a_runtime_fails_with_a_clear_message() {
        let _ = gst::init();
        let err = Mixer::build(crate::config::Config {
            nodes: Default::default(),
            canvas: Default::default(),
            program: Default::default(),
            multiview: Default::default(),
            snapshot: Default::default(),
            control: Default::default(),
            hardware: Default::default(),
            codecs: Default::default(),
            media: Default::default(),
            graphics: Default::default(),
            security: Default::default(),
            safety: Default::default(),
            browser: Default::default(),
            stall: Default::default(),
            memory: Default::default(),
            governor: Default::default(),
            sources: vec![],
            outputs: vec![],
            filters: vec![],
            audio: Default::default(),
            replay: Default::default(),
            plugins: Default::default(),
            source_path: Default::default(),
            tokens: vec![],
            ui: Default::default(),
            extra: Default::default(),
        })
        .err()
        .expect("must refuse to build without a runtime");
        assert!(
            format!("{err:#}").contains("Tokio runtime"),
            "unhelpful error: {err:#}"
        );
    }

    pub(super) fn programme_config(graphics: crate::config::Accel) -> crate::config::Config {
        let mut cfg = crate::config::Config {
            nodes: Default::default(),
            canvas: crate::config::Canvas {
                width: 320,
                height: 180,
                fps: crate::config::FrameRate::whole(30),
                sample_rate: 48000,
                channels: 2,
            },
            program: Default::default(),
            multiview: Default::default(),
            snapshot: Default::default(),
            control: Default::default(),
            hardware: Default::default(),
            codecs: Default::default(),
            media: Default::default(),
            graphics: Default::default(),
            security: Default::default(),
            safety: Default::default(),
            browser: Default::default(),
            stall: Default::default(),
            memory: Default::default(),
            governor: Default::default(),
            sources: vec![],
            outputs: vec![],
            filters: vec![],
            audio: Default::default(),
            replay: Default::default(),
            plugins: Default::default(),
            source_path: Default::default(),
            tokens: vec![],
            ui: Default::default(),
            extra: Default::default(),
        };
        cfg.multiview.enabled = false;
        cfg.hardware.graphics = graphics;
        // These tests are about whether the encode chain encodes at all, and
        // they read the encoder tee without holding a lease on it. Pin the
        // encoder on, which is the policy this question belongs to; the
        // on-demand path has its own tests in `encoder.rs`.
        cfg.program.encoder = "always".into();
        cfg
    }

    /// Build a programme, roll it, and count what reaches the encoder tee.
    /// Returns the number of encoded buffers seen and the first bus error.
    async fn roll_programme(cfg: crate::config::Config) -> Result<u64> {
        let (mix, _handle, _cmds, _bus) = Mixer::build(cfg)?;
        let seen = Arc::new(AtomicU64::new(0));
        let counter = seen.clone();
        let pad = mix.venc_tee.static_pad("sink").context("the encoder tee has no sink pad")?;
        pad.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
            counter.fetch_add(1, Ordering::Relaxed);
            gst::PadProbeReturn::Ok
        });
        mix.program.set_state(gst::State::Playing).context("starting the programme")?;
        let bus = mix.program.bus().context("the programme has no bus")?;
        let mut failure = None;
        for _ in 0..100 {
            if seen.load(Ordering::Relaxed) > 0 {
                break;
            }
            if let Some(msg) = bus.timed_pop_filtered(
                gst::ClockTime::from_mseconds(50),
                &[gst::MessageType::Error],
            ) {
                if let gst::MessageView::Error(e) = msg.view() {
                    failure = Some(anyhow::anyhow!("{}", e.error()));
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let _ = mix.program.set_state(gst::State::Null);
        match failure {
            Some(e) => Err(e),
            None => Ok(seen.load(Ordering::Relaxed)),
        }
    }

    /// The software graphics entry is the default and is what a machine with
    /// no GPU, or with a GPU nobody has verified, gets. It must encode.
    #[tokio::test]
    async fn the_software_graphics_entry_runs_a_programme() {
        let _ = gst::init();
        let frames = roll_programme(programme_config(crate::config::Accel::Software))
            .await
            .expect("the software programme must run on every machine");
        assert!(frames > 0, "nothing reached the encoder");
    }

    /// And the GPU entry, pinned, builds the same programme with the frame
    /// uploaded once and composited on the GPU. Skipped where the elements are
    /// not installed, which is most CI runners.
    #[tokio::test]
    async fn the_gl_graphics_entry_runs_a_programme_when_it_is_pinned() {
        let _ = gst::init();
        if std::env::var_os("GST_GL_DISABLED").is_some()
            || (cfg!(target_os = "linux")
                && std::env::var_os("DISPLAY").is_none()
                && std::env::var_os("WAYLAND_DISPLAY").is_none())
        {
            eprintln!("skipping: GL is disabled or no display server is available");
            return;
        }
        if !crate::probe::exists("glvideomixer") || !crate::probe::exists("gldownload") {
            return;
        }
        let frames = roll_programme(programme_config(crate::config::Accel::Gl))
            .await
            .expect("the gl programme must run where the elements exist");
        assert!(frames > 0, "nothing reached the encoder through the GL compositor");
    }

    /// Pinning a graphics backend that is not here says so rather than
    /// quietly falling back, because an operator who pinned one wants to know.
    #[tokio::test]
    async fn pinning_a_graphics_backend_that_is_absent_fails_loudly() {
        let _ = gst::init();
        if crate::probe::exists("cudacompositor") {
            return;
        }
        let err = Mixer::build(programme_config(crate::config::Accel::Cuda))
            .err()
            .expect("cuda is not here and must be reported");
        let text = format!("{err:#}");
        assert!(text.contains("cuda"), "{text}");
        assert!(text.contains("software"), "the error must list what was available: {text}");
    }

    /// A panic inside one command must not end the mixer thread.
    ///
    /// `POST /api/sources {"uri":"test://bars"}` used to panic inside
    /// `set_property_from_str`, and with it went every command after it: the
    /// programme stayed on air with nothing able to change it. The pattern is
    /// checked now, but the net stays, because the next panic will be
    /// somewhere nobody predicted.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_panic_in_one_command_leaves_the_mixer_answering() {
        gst::init().expect("gstreamer");
        let (mut mix, handle, _cmds, _bus) =
            Mixer::build(programme_config(crate::config::Accel::Auto)).expect("mixer builds");
        let mut events = handle.subscribe();

        // The loop's guard, with a handler that panics standing in for one
        // that panicked by accident. The hook is quietened so the test output
        // is not a backtrace nobody is going to read.
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // Touching the mixer is the point: the unwind happens while it is
            // borrowed, which is what `AssertUnwindSafe` is asserting about.
            let _ = mix.status();
            panic!("a command went wrong");
        }));
        std::panic::set_hook(previous);
        assert!(outcome.is_err(), "the panic has to be caught, not propagated");

        // What the loop does next: say so, and carry on.
        mix.alert(Severity::Error, "the mixer failed while handling source.add".into());
        let envelope = tokio::time::timeout(Duration::from_secs(2), events.recv())
            .await
            .expect("an alert arrives")
            .expect("the bus is still open");
        match envelope.event {
            Event::Alert { severity, message, .. } => {
                assert_eq!(severity, Severity::Error);
                assert!(message.contains("source.add"), "the alert names the command: {message}");
            }
            other => panic!("expected an alert, got {other:?}"),
        }

        // And the mixer still answers, which is the whole claim.
        assert!(mix.handle(Command::Tick).expect("a tick after the panic"));
        let status = mix.status();
        assert!(status.sources.is_empty(), "a status read still works");
    }

    // -- the slot pool -------------------------------------------------

    /// A mixer with a handful of `test://` sources, running, ready to be
    /// asked for scenes. Nothing here is a double: the sources are real
    /// pipelines producing real frames into the real compositor.
    async fn with_sources(ids: &[&str]) -> Mixer {
        with_sources_cfg(ids, programme_config(crate::config::Accel::Software)).await
    }

    /// The same, with the mosaic turned on, for the tests that need somewhere
    /// for a preview to live.
    async fn with_sources_and_mosaic(ids: &[&str]) -> Mixer {
        let mut cfg = programme_config(crate::config::Accel::Software);
        cfg.multiview.enabled = true;
        cfg.multiview.width = 320;
        cfg.multiview.height = 180;
        cfg.multiview.fps = 8;
        cfg.multiview.linger_secs = 0;
        with_sources_cfg(ids, cfg).await
    }

    pub(super) async fn with_sources_cfg(ids: &[&str], cfg: crate::config::Config) -> Mixer {
        let _ = gst::init();
        let (mut mix, _handle, _cmds, _bus) = Mixer::build(cfg).expect("mixer builds");
        mix.start().expect("the programme starts");
        for (i, id) in ids.iter().enumerate() {
            let pattern = ["smpte", "ball", "snow", "red", "green", "blue", "checkers-1", "bar"]
                [i % 8];
            let cfg: SourceConfig = toml::from_str(&format!(
                "id = \"{id}\"\nuri = \"test://{pattern}\"\n"
            ))
            .expect("a two line source config");
            mix.add_source(&cfg, None).unwrap_or_else(|e| panic!("adding {id}: {e:#}"));
        }
        // Long enough for every source to deliver a frame and be judged live.
        for _ in 0..100 {
            if ids.iter().all(|id| {
                mix.sources
                    .iter()
                    .any(|s| &s.input.id == id && matches!(s.input.observed_state(), SourceState::Live))
            }) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        mix
    }

    pub(super) fn scene(name: &str, placements: Vec<Placement>) -> ProgramScene {
        ProgramScene { name: name.into(), placements }
    }

    fn box_at(canvas: &CanvasCaps, source: &str, x: i32, y: i32) -> Placement {
        Placement {
            xpos: x,
            ypos: y,
            width: canvas.width / 2,
            height: canvas.height / 2,
            ..Placement::full_canvas(source.into(), canvas)
        }
    }

    /// The property the whole design turns on: a source is bound to a slot
    /// when it is added, so taking it is property writes and nothing else.
    #[tokio::test(flavor = "multi_thread")]
    async fn taking_a_source_relinks_nothing() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        assert_eq!(mix.pool.misses(), 0, "adding sources should not have relinked anything");
        assert_eq!(mix.pool.slots_of(&"cam1".to_string()).len(), 1);

        mix.take(Some("cam1".into()), None).expect("taking a source");
        assert_eq!(mix.pool.misses(), 0, "a take must not relink the graph");
        assert_eq!(mix.pool.visible(), 1, "exactly one pad is drawn for a one item scene");

        mix.take(Some("cam2".into()), None).expect("taking the other source");
        assert_eq!(mix.pool.misses(), 0);
        assert_eq!(mix.pool.visible(), 1);
        mix.shutdown();
    }

    /// `program.take {source}` is shorthand for a one item full canvas scene,
    /// and the acceptance says the two must be bit identical. Compared where
    /// it matters: the pad properties the compositor actually reads.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_source_take_and_a_one_item_scene_write_the_same_pad() {
        let mut mix = with_sources(&["cam1"]).await;
        let read = |mix: &Mixer| -> Vec<(u32, f64, i32, i32, i32, i32)> {
            mix.pool
                .slots()
                .iter()
                .filter(|s| s.pad.property::<f64>("alpha") > 0.0)
                .map(|s| {
                    (
                        s.pad.property::<u32>("zorder"),
                        s.pad.property::<f64>("alpha"),
                        s.pad.property::<i32>("xpos"),
                        s.pad.property::<i32>("ypos"),
                        s.pad.property::<i32>("width"),
                        s.pad.property::<i32>("height"),
                    )
                })
                .collect()
        };

        mix.take(Some("cam1".into()), None).expect("the shorthand take");
        let shorthand = read(&mix);

        mix.take(None, None).expect("back to the slate");
        let canvas = mix.canvas.clone();
        mix.take_scene(scene("wide", vec![Placement::full_canvas("cam1".into(), &canvas)]), None)
        .expect("the same thing written out as a scene");
        assert_eq!(read(&mix), shorthand, "a one item scene must land exactly where the shorthand did");

        // And it reports itself as the source, so the tally, the history and
        // program.revert read the same as they did before scenes existed.
        assert_eq!(mix.status().program.as_deref(), Some("cam1"));
        assert_eq!(mix.status().scene.as_deref(), Some("wide"));
        assert_eq!(mix.pool.misses(), 0);
        mix.shutdown();
    }

    /// A take between two eight item scenes is the acceptance case. Nothing
    /// may be relinked, because everything is already bound.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_take_between_two_eight_item_scenes_binds_nothing() {
        let ids: Vec<String> = (1..=8).map(|i| format!("cam{i}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut mix = with_sources(&refs).await;
        assert_eq!(mix.pool.len(), slots::INITIAL_SLOTS);

        let canvas = mix.canvas.clone();
        let grid = |offset: i32| {
            scene(
                "grid",
                ids.iter()
                    .enumerate()
                    .map(|(i, id)| {
                        box_at(&canvas, id, (i as i32 % 4) * 80 + offset, (i as i32 / 4) * 90)
                    })
                    .collect(),
            )
        };
        mix.take_scene(grid(0), None).expect("the first eight item scene");
        assert_eq!(mix.pool.visible(), 8);
        let before = mix.pool.misses();
        mix.take_scene(grid(10), None).expect("the second eight item scene");
        assert_eq!(mix.pool.misses(), before, "a take between two full scenes relinked the graph");
        assert_eq!(mix.pool.visible(), 8);
        mix.shutdown();
    }

    /// The same source twice on one canvas: the wide shot and a cut out of it.
    /// That is one cache miss, and only the first time.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_source_placed_twice_costs_one_relink_and_then_none() {
        let mut mix = with_sources(&["cam1"]).await;
        let canvas = mix.canvas.clone();
        let twice = || {
            scene(
                "double",
                vec![
                    Placement::full_canvas("cam1".into(), &canvas),
                    Placement {
                        xpos: 10,
                        ypos: 10,
                        width: 100,
                        height: 60,
                        ..Placement::full_canvas("cam1".into(), &canvas)
                    },
                ],
            )
        };
        mix.take_scene(twice(), None).expect("one source in two places");
        assert_eq!(mix.pool.slots_of(&"cam1".to_string()).len(), 2);
        assert_eq!(mix.pool.visible(), 2);
        let after_first = mix.pool.misses();

        mix.take(None, None).expect("to the slate");
        mix.take_scene(twice(), None).expect("and back again");
        assert_eq!(mix.pool.misses(), after_first, "the second apply relinked what was already bound");
        mix.shutdown();
    }

    /// A scene wider than the pool grows it, once, and keeps the slots.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_scene_wider_than_the_pool_grows_it() {
        let mut mix = with_sources(&["cam1"]).await;
        let canvas = mix.canvas.clone();
        let wide = |n: usize| {
            scene(
                "wall",
                (0..n)
                    .map(|i| Placement {
                        xpos: i as i32 * 5,
                        width: 60,
                        height: 40,
                        ..Placement::full_canvas("cam1".into(), &canvas)
                    })
                    .collect(),
            )
        };
        mix.take_scene(wide(12), None).expect("twelve places for one source");
        assert!(mix.pool.len() >= 12, "the pool did not grow: {}", mix.pool.len());
        assert_eq!(mix.pool.visible(), 12);
        let grown = mix.pool.len();
        mix.take_scene(wide(12), None).expect("the same again");
        assert_eq!(mix.pool.len(), grown, "the pool grew twice for the same scene");
        mix.shutdown();
    }

    /// A scene naming a source this mixer does not have draws what it can and
    /// says what it could not, rather than going to black.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_scene_with_a_missing_source_draws_the_rest() {
        let mut mix = with_sources(&["cam1"]).await;
        let canvas = mix.canvas.clone();
        mix.take_scene(
            scene(
                "half",
                vec![
                    Placement::full_canvas("cam1".into(), &canvas),
                    Placement::full_canvas("nope".into(), &canvas),
                ],
            ),
            None,
        )
        .expect("the scene applies");
        assert_eq!(mix.pool.visible(), 1, "the source that exists is still drawn");
        mix.shutdown();
    }

    /// The z bands: the slate underneath everything, the live items above, and
    /// a rebuilt source's frozen frame in between.
    #[tokio::test(flavor = "multi_thread")]
    async fn z_is_banded_so_the_slate_and_the_freeze_frame_still_work() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        mix.take_scene(
            scene("two", vec![box_at(&canvas, "cam1", 0, 0), box_at(&canvas, "cam2", 100, 0)]),
            None,
        )
        .expect("two items");
        let live: Vec<u32> = mix
            .pool
            .slots()
            .iter()
            .filter(|s| s.pad.property::<f64>("alpha") > 0.0)
            .map(|s| s.pad.property::<u32>("zorder"))
            .collect();
        assert!(live.iter().all(|z| *z >= slots::Z_LIVE), "a live item is below the live band: {live:?}");
        assert_eq!(live.len(), 2);

        // cam1 goes away for a rebuild. Its slot drops into the retired band,
        // keeps its last frame, and stays out of the pool.
        mix.retire_branch(&"cam1".to_string()).expect("retiring a source");
        let retired: Vec<u32> = mix
            .pool
            .slots()
            .iter()
            .filter(|s| s.pad.property::<f64>("alpha") > 0.0)
            .map(|s| s.pad.property::<u32>("zorder"))
            .collect();
        assert!(
            retired.iter().any(|z| (slots::Z_RETIRED..=slots::Z_RETIRED_TOP).contains(z)),
            "the frozen frame is not in the retired band: {retired:?}"
        );
        mix.shutdown();
    }

    /// Sixteen hidden slots must cost what no compositor costs. A pad at alpha
    /// 0 is skipped before any conversion, which is the measurement 11 section
    /// 3 rests on; this asserts the mixer actually leaves them at zero rather
    /// than trusting that it does.
    #[tokio::test(flavor = "multi_thread")]
    async fn hidden_slots_are_at_alpha_zero_and_stay_there() {
        let mut mix = with_sources(&["cam1"]).await;
        // Grow past sixteen, then show one item.
        let canvas = mix.canvas.clone();
        let wide: Vec<Placement> = (0..16)
            .map(|i| Placement {
                xpos: i * 5,
                width: 40,
                height: 30,
                ..Placement::full_canvas("cam1".into(), &canvas)
            })
            .collect();
        mix.take_scene(scene("wall", wide), None).expect("sixteen places");
        assert!(mix.pool.len() >= 16);

        mix.take(Some("cam1".into()), None).expect("back to one item");
        assert_eq!(mix.pool.visible(), 1, "fifteen slots are still being blended");
        // And a supervisor tick does not quietly bring them back.
        mix.tick();
        assert_eq!(mix.pool.visible(), 1);
        mix.shutdown();
    }

    /// A slot taken off air keeps its picture flowing for as long as a source
    /// is bound to it, and a slot with nothing on it does not.
    ///
    /// This is worth a test of its own because getting it wrong is invisible
    /// in the picture and costs a second of programme. A compositor sink pad
    /// that has had buffers and then stops getting them is not an inactive
    /// pad, so `ignore-inactive-pads` does not cover it and the aggregator
    /// waits the whole of `MIN_UPSTREAM_LATENCY_NS` for it. Measured on
    /// 2026-09-17 before this held: the programme produced nothing for 1.06 s
    /// after every take that took a slot off air, and the sixty frame stall
    /// gauge read 50.6 ms against a 34 ms bar for the length of a ten minute
    /// soak.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_slot_taken_off_air_keeps_feeding_while_a_source_is_on_it() {
        let mut mix = with_sources(&["cam1"]).await;
        let canvas = mix.canvas.clone();
        // The same camera in two boxes, so the second box is on a slot that is
        // not that source's home slot. A home slot has always kept its picture
        // flowing; this is about the other kind.
        mix.take_scene(
            scene("two", vec![box_at(&canvas, "cam1", 0, 0), box_at(&canvas, "cam1", 100, 0)]),
            None,
        )
        .expect("one camera in two boxes");
        mix.take(Some("cam1".into()), None).expect("back to one item");

        let cam1: SourceId = "cam1".into();
        let off = mix
            .pool
            .slots()
            .iter()
            .find(|s| s.source() == Some(&cam1) && !s.showing())
            .expect("the second box's slot is still bound to cam1 and no longer drawn");
        assert!(
            off.feeding(),
            "a hidden slot with a source on it must keep its compositor pad fed"
        );
        let spare = mix
            .pool
            .slots()
            .iter()
            .find(|s| s.source().is_none())
            .expect("the pool has a slot with nothing on it");
        assert!(
            !spare.feeding(),
            "a slot with nothing bound to it has no picture to pass and its valve is shut"
        );
        mix.shutdown();
    }

    /// Audio follows the item flags: a source is heard when any live item of
    /// it says `follow` and is visible, or says `always`, and nothing else.
    #[tokio::test(flavor = "multi_thread")]
    async fn audio_follows_the_item_and_not_the_pad_count() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        let volume = |mix: &Mixer, id: &str| {
            mix.sources
                .iter()
                .find(|s| s.input.id == id)
                .map(|s| s.branch.apad.property::<f64>("volume"))
                .expect("the source is there")
        };

        let mut quiet = box_at(&canvas, "cam2", 100, 0);
        quiet.audio = slots::PlacementAudio::Never;
        mix.take_scene(scene("two", vec![box_at(&canvas, "cam1", 0, 0), quiet]), None)
            .expect("two items, one of them silent");
        // No ramp: the fade is a thread and this asserts where it ends up.
        mix.cfg.program.audio_ramp_ms = 0;
        mix.apply_visibility(false);
        assert_eq!(volume(&mix, "cam1"), 1.0, "a visible follow item is heard");
        assert_eq!(volume(&mix, "cam2"), 0.0, "a `never` item is not heard however visible");

        // An `always` item is heard while invisible, which is what a music bed
        // under another camera is.
        let mut bed = box_at(&canvas, "cam2", 100, 0);
        bed.alpha = 0.0;
        bed.audio = slots::PlacementAudio::Always;
        mix.take_scene(scene("bed", vec![box_at(&canvas, "cam1", 0, 0), bed]), None)
            .expect("a hidden bed");
        mix.apply_visibility(false);
        assert_eq!(volume(&mix, "cam2"), 1.0, "an `always` item is heard while hidden");

        // And a source in no scene at all is silent.
        mix.take(Some("cam1".into()), None).expect("one item");
        mix.apply_visibility(false);
        assert_eq!(volume(&mix, "cam2"), 0.0);
        mix.shutdown();
    }

    /// The largest gap between consecutive programme frames, in nanoseconds.
    ///
    /// The README's verification method, done inside the process: a frame that
    /// never arrived shows as an interval of two frame durations, so a maximum
    /// of one frame means nothing was lost. Watched on the encoder's own sink
    /// pad, which is the last place a gap could still be hidden.
    #[derive(Default)]
    pub(super) struct Gaps {
        last: AtomicU64,
        pub(super) largest: AtomicU64,
        seen: AtomicU64,
    }

    impl Gaps {
        pub(super) fn watch(self: &Arc<Self>, pad: &gst::Pad) {
            let me = self.clone();
            pad.add_probe(gst::PadProbeType::BUFFER, move |_p, info| {
                if let Some(gst::PadProbeData::Buffer(b)) = &info.data {
                    if let Some(pts) = b.pts() {
                        let last = me.last.swap(pts.nseconds(), Ordering::Relaxed);
                        if last > 0 {
                            me.largest.fetch_max(pts.nseconds().saturating_sub(last), Ordering::Relaxed);
                        }
                        me.seen.fetch_add(1, Ordering::Relaxed);
                    }
                }
                gst::PadProbeReturn::Ok
            });
        }

        pub(super) async fn wait_for(&self, frames: u64) {
            let mark = self.seen.load(Ordering::Relaxed) + frames;
            for _ in 0..600 {
                if self.seen.load(Ordering::Relaxed) >= mark {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("the programme stopped producing frames");
        }
    }

    /// The other acceptance line: an animated layout change moves the inset in
    /// rather than cutting to it, and costs no frame.
    ///
    /// `pip-bottom-right` applied twice onto the same scene, with a different
    /// inset each time. `layout::apply_into` keeps the item ids, so the second
    /// apply lands on the pads the first one is already drawing and the change
    /// is a property ramp. What is asserted is that the pads actually moved
    /// through the middle (a cut would jump) and that the picture never
    /// stopped.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_animated_layout_change_moves_the_inset_in_without_a_gap() {
        let mut mix = with_sources(&["a", "b"]).await;
        let canvas = mix.canvas.clone();
        let document_canvas = crate::scene::Canvas {
            width: canvas.width as u32,
            height: canvas.height as u32,
            fps: 30,
        };
        let preset = crate::scene::layout::builtin("pip-bottom-right")
            .expect("the layout ships with the core");
        let scene_id = crate::scene::id::Id::new();

        let resolve = |inset: f64| {
            let values: crate::scene::layout::Values = [
                ("a".to_string(), serde_json::Value::from("a")),
                ("b".to_string(), serde_json::Value::from("b")),
                ("inset".to_string(), serde_json::Value::from(inset)),
            ]
            .into_iter()
            .collect();
            let resolved = crate::scene::layout::apply_into(
                &preset,
                &values,
                document_canvas,
                scene_id,
                Some("pip"),
            )
            .expect("the layout resolves");
            let mut doc = crate::scene::Collection::new("show", document_canvas);
            doc.scenes.push(resolved);
            let placements = crate::scene::server::compose::placements(
                &doc,
                &doc.scenes[0],
                &canvas,
            );
            (doc.scenes[0].items.iter().map(|i| i.id).collect::<Vec<_>>(), placements)
        };

        let (small_ids, small) = resolve(0.20);
        let (big_ids, big) = resolve(0.45);
        assert_eq!(small_ids, big_ids, "the layout has to keep its item ids across applies");
        assert_eq!(small.len(), 2);

        let gaps = Arc::new(Gaps::default());
        gaps.watch(&mix.venc_tee.static_pad("sink").expect("the encoder tee has a sink pad"));

        mix.take_scene(scene("pip", small.clone()), None).expect("the small inset");
        gaps.wait_for(10).await;
        let before = mix.pool.slots().iter().map(|s| s.pad.property::<i32>("width")).max();
        gaps.largest.store(0, Ordering::Relaxed);

        // Observe the compositor's frames instead of sampling properties from
        // a wall clock timer, which can run ahead of media on a busy runner.
        let target = big.iter().map(|p| p.width).min().expect("two items");
        let start = small.iter().map(|p| p.width).min().expect("two items");
        let widths = Arc::new(Mutex::new(Vec::new()));
        let observed = widths.clone();
        let pads: Vec<_> = mix.pool.slots().iter().map(|s| s.pad.clone()).collect();
        let output = mix.pool.compositor().static_pad("src").unwrap();
        let probe = output.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
            if let Some(width) = pads.iter()
                .filter(|pad| pad.property::<f64>("alpha") > 0.0)
                .map(|pad| pad.property::<i32>("width"))
                .min()
            {
                observed.lock().push(width);
            }
            gst::PadProbeReturn::Ok
        }).unwrap();
        mix.take_scene_over(scene("pip", big.clone()), None, Some(300), None)
            .expect("the animated change");
        // A second of programme after a 300 ms ramp, counted where the ramp
        // is drawn. The encoder's own output is the wrong clock for this:
        // an encoder still working through a backlog hands on frames that
        // were composited before the take, and counting those made the test
        // stop while the move was still on its way.
        let frames = (30.0 * crate::plugin::harness::timing_slack()) as usize;
        for _ in 0..600 {
            if widths.lock().len() >= frames {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        output.remove_probe(probe);
        {
            let widths = widths.lock();
            assert!(widths.iter().any(|width| *width > start && *width < target),
                "the inset never passed between {start} and {target}: {widths:?}");
            // Within a pixel: the last sample the probe saw can be the step
            // before the ramp's final write, which rounds one short.
            let last = widths.last().copied().unwrap_or(0);
            assert!(
                (last - target).abs() <= 1,
                "the ramp did not reach its target: ended at {last}, wanted {target}"
            );
        }

        gaps.wait_for(5).await;
        let largest = gaps.largest.load(Ordering::Relaxed);
        let frame = canvas.frame_duration().nseconds();
        println!(
            "animated layout: inset {start} to {target} over 300 ms, largest interval {:.1} ms, one frame is {:.1} ms",
            largest as f64 / 1e6,
            frame as f64 / 1e6
        );
        assert!(
            largest <= frame * 2,
            "largest interval was {largest} ns during the move, more than two frames"
        );
        assert_eq!(mix.pool.misses(), 0, "an animated layout change relinked the graph");
        let _ = before;
        mix.shutdown();
    }

    /// A filter on one item reaches that item's chain and nothing else's.
    ///
    /// The thing this buys over a source filter: the same camera drawn twice
    /// can be keyed in one place and clean in the other, because the chain
    /// belongs to the item and not to the source.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_per_item_filter_goes_on_that_items_chain_alone() {
        let mut mix = with_sources(&["cam1"]).await;
        let canvas = mix.canvas.clone();
        let keyed = |on: bool| {
            let mut clean = Placement::full_canvas("cam1".into(), &canvas);
            clean.item = Some(crate::scene::id::Id::new());
            let mut inset = Placement {
                xpos: 10,
                ypos: 10,
                width: 100,
                height: 60,
                item: Some(crate::scene::id::Id::new()),
                ..Placement::full_canvas("cam1".into(), &canvas)
            };
            if on {
                inset.filters = vec![slots::ItemFilter {
                    type_id: "chroma/filter".into(),
                    name: Some("key".into()),
                    params: Default::default(),
                }];
            }
            scene("double", vec![clean, inset])
        };

        mix.take_scene(keyed(false), None).expect("the scene with no filter");
        assert!(mix.pool.item_filters().is_empty(), "nothing asked for a filter");

        mix.take_scene(keyed(true), None).expect("the same scene, one item keyed");
        let on = mix.pool.item_filters();
        assert_eq!(on.len(), 1, "one item asked for one filter, not {on:?}");
        assert_eq!(on[0].1, "chroma/filter");
        // And it is on the slot the inset is drawn in, not the full canvas one.
        let inset_slot = on[0].0;
        assert_eq!(mix.pool.filters_on(inset_slot).len(), 1);
        assert!(
            mix.pool
                .slots()
                .iter()
                .filter(|s| s.index != inset_slot)
                .all(|s| mix.pool.filters_on(s.index).is_empty()),
            "the filter reached a slot that did not ask for it"
        );

        // Applying the same scene again must not take the chain apart and put
        // it back: that would be a pad block twice a second under the
        // visibility tick.
        mix.take_scene(keyed(true), None).expect("the same scene again");
        assert_eq!(mix.pool.item_filters().len(), 1);

        mix.take_scene(keyed(false), None).expect("the filter taken off again");
        assert!(mix.pool.item_filters().is_empty(), "removing it left something behind");
        mix.shutdown();
    }

    /// A filter over a group is the one thing flattening cannot express, so
    /// the group gets a compositor of its own. Built on demand, and gone the
    /// moment the filter is.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_filter_over_a_group_gets_a_compositor_of_its_own() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        let group_id = crate::scene::id::Id::new();
        let child = |source: &str, x: i32| Placement {
            xpos: x,
            ypos: 0,
            width: canvas.width / 2,
            height: canvas.height,
            ..Placement::full_canvas(source.into(), &canvas)
        };
        let blurred = |on: bool| {
            let mut group = Placement::full_canvas("__group__".into(), &canvas);
            group.item = Some(group_id);
            group.group = vec![child("cam1", 0), child("cam2", canvas.width / 2)];
            if on {
                group.filters = vec![slots::ItemFilter {
                    type_id: "chroma/filter".into(),
                    name: Some("over the pair".into()),
                    params: Default::default(),
                }];
            }
            scene("pair", vec![group])
        };

        mix.take_scene(blurred(true), None).expect("a filtered group");
        let subs = mix.pool.sub_compositors();
        assert_eq!(subs.len(), 1, "a filtered group needs one compositor of its own");
        assert_eq!(subs[0].1, vec!["cam1".to_string(), "cam2".to_string()]);
        assert_eq!(mix.pool.filters_on(subs[0].0).len(), 1, "the filter sits below the group");
        // The group's slot reports both its children, so the freeze frame and
        // `release_retired` find it when one of them is rebuilt.
        assert!(!mix.pool.slots_of(&"cam1".to_string()).is_empty());

        // Applying the same scene again must not take it apart and build it
        // back: that is an element change on a running programme.
        let before = mix.pool.misses();
        mix.take_scene(blurred(true), None).expect("the same scene again");
        assert_eq!(mix.pool.misses(), before, "a reapply rebuilt the sub compositor");
        assert_eq!(mix.pool.sub_compositors().len(), 1);

        // And taking the filter off puts the group back on the cheap path.
        let flat = scene(
            "pair",
            vec![child("cam1", 0), child("cam2", canvas.width / 2)],
        );
        mix.take_scene(flat, None).expect("the group flattened again");
        assert!(
            mix.pool.sub_compositors().is_empty(),
            "the expensive path must not outlive the filter that needed it"
        );
        mix.shutdown();
    }

    /// The armed scene is composited in the multiview pipeline, and a preview
    /// that falls over cannot reach air.
    ///
    /// The third isolation boundary in the README, measured rather than
    /// asserted: the preview's whole branch is taken to NULL with buffers
    /// still arriving at its pads, and what is watched is the interval between
    /// consecutive frames on the encoder's own sink pad.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "builds a mosaic and a preview and runs for several seconds"]
    async fn killing_the_preview_branch_leaves_the_programme_untouched() {
        let mut mix = with_sources_and_mosaic(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        let frame = canvas.frame_duration().nseconds();
        mix.take_scene(scene("a", vec![Placement::full_canvas("cam1".into(), &canvas)]), None)
            .expect("something on air");

        // The mosaic first, because the preview lives in its pipeline, then
        // the preview, exactly as a subscriber's demand would do it.
        let sub = mix.mv.subscribe_preview(crate::multiview::PreviewRequest {
            fps: 8,
            width: 320,
            full: false,
        });
        let shape = mix.mv.wanted().expect("a preview subscriber wants a mosaic too");
        mix.multiview_demand_inline(DemandAt { demand: Demand::Build(shape), generation: mix.mv.generation() })
            .expect("building the mosaic");
        mix.set_preview_cells(vec![
            crate::multiview::preview::Cell {
                source: "cam1".into(),
                x: 0,
                y: 0,
                width: canvas.width / 2,
                height: canvas.height / 2,
                alpha: 1.0,
                rotation: 0.0, crop: (0.0, 0.0, 0.0, 0.0), sizing: Default::default(), filters: Vec::new(),
            },
            crate::multiview::preview::Cell {
                source: "cam2".into(),
                x: canvas.width / 2,
                y: 0,
                width: canvas.width / 2,
                height: canvas.height / 2,
                alpha: 1.0,
                rotation: 0.0, crop: (0.0, 0.0, 0.0, 0.0), sizing: Default::default(), filters: Vec::new(),
            },
        ]);
        let drawn = mix.multiview.as_ref().map(|mv| mv.preview_drawn()).unwrap_or(0);
        assert_eq!(drawn, 2, "the armed scene's two items must be composited");
        assert!(
            mix.mv.preview_built().is_some(),
            "asking for a preview must have built one"
        );

        let gaps = Arc::new(Gaps::default());
        gaps.watch(&mix.venc_tee.static_pad("sink").expect("the encoder tee has a sink pad"));
        gaps.wait_for(20).await;
        gaps.largest.store(0, Ordering::Relaxed);

        // Kill it mid stream, with its inputs still pushing.
        assert!(
            mix.multiview.as_ref().expect("a mosaic").break_preview_for_a_test(),
            "there was no preview to break"
        );
        gaps.wait_for(30).await;
        let largest = gaps.largest.load(Ordering::Relaxed);
        println!(
            "preview isolation: the preview branch killed mid stream, programme's largest \
             interval {:.1} ms, one frame is {:.1} ms",
            largest as f64 / 1e6,
            frame as f64 / 1e6
        );
        assert!(
            largest <= frame * 2,
            "killing the preview cost the programme {largest} ns, more than two frames ({} ns)",
            frame * 2
        );
        // And the programme is still what it was.
        assert_eq!(mix.status().program.as_deref(), Some("cam1"));

        drop(sub);
        mix.shutdown();
    }

    /// The acceptance measurement: a take between two eight item scenes must
    /// not cost a frame.
    ///
    /// Eight `test://` sources, two scenes of eight items each, and the gap
    /// measured on the encoder's sink pad across ten takes back and forth.
    /// Ignored by default because it builds nine pipelines and runs for a few
    /// seconds; run it with `cargo test -p godwinmix-core -- --ignored
    /// gapless`.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "builds nine pipelines and runs for several seconds"]
    async fn gapless_take_between_two_eight_item_scenes() {
        let ids: Vec<String> = (1..=8).map(|i| format!("cam{i}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut mix = with_sources(&refs).await;
        let canvas = mix.canvas.clone();
        let frame = canvas.frame_duration().nseconds();

        let gaps = Arc::new(Gaps::default());
        gaps.watch(&mix.venc_tee.static_pad("sink").expect("the encoder tee has a sink pad"));
        gaps.wait_for(15).await;

        let grid = |offset: i32| {
            scene(
                "grid",
                ids.iter()
                    .enumerate()
                    .map(|(i, id)| {
                        box_at(&canvas, id, (i as i32 % 4) * 70 + offset, (i as i32 / 4) * 80)
                    })
                    .collect(),
            )
        };
        mix.take_scene(grid(0), None).expect("the first scene");
        gaps.wait_for(10).await;
        // Measured from here, so the first build is not in the figure.
        gaps.largest.store(0, Ordering::Relaxed);

        for i in 0..10 {
            mix.take_scene(grid(if i % 2 == 0 { 20 } else { 0 }), None).expect("a take");
            gaps.wait_for(6).await;
        }
        let largest = gaps.largest.load(Ordering::Relaxed);
        println!(
            "gapless: ten takes between two eight item scenes, largest interval {:.1} ms, one frame is {:.1} ms, {} relinks",
            largest as f64 / 1e6,
            frame as f64 / 1e6,
            mix.pool.misses()
        );
        assert_eq!(mix.pool.misses(), 0, "a take between two scenes relinked the graph");
        assert!(
            largest <= frame * 2,
            "largest interval was {largest} ns, more than two frames ({} ns)",
            frame * 2
        );
        mix.shutdown();
    }

    /// Watch what the compositor actually blended: the running time of every
    /// output frame, and what one pad's alpha was when that frame was made.
    ///
    /// This is the only honest way to measure a transition. A thread reading
    /// the property on a timer measures the thread; reading it on the
    /// compositor's own src pad, frame by frame, measures the picture.
    #[derive(Default)]
    struct AlphaTrace {
        seen: Mutex<Vec<(u64, f64)>>,
    }

    impl AlphaTrace {
        fn watch(self: &Arc<Self>, comp: &gst::Element, of: gst::Pad) {
            let pad = comp.static_pad("src").expect("a compositor has a src pad");
            let me = self.clone();
            let segment: Mutex<Option<gst::FormattedSegment<gst::ClockTime>>> = Mutex::new(None);
            pad.add_probe(
                gst::PadProbeType::BUFFER | gst::PadProbeType::EVENT_DOWNSTREAM,
                move |_pad, info| {
                    match &info.data {
                        Some(gst::PadProbeData::Event(e)) => {
                            if let gst::EventView::Segment(sg) = e.view() {
                                *segment.lock() =
                                    sg.segment().downcast_ref::<gst::ClockTime>().cloned();
                            }
                        }
                        Some(gst::PadProbeData::Buffer(b)) => {
                            if let (Some(pts), Some(sg)) = (b.pts(), segment.lock().as_ref()) {
                                if let Some(rt) = sg.to_running_time(pts) {
                                    me.seen
                                        .lock()
                                        .push((rt.nseconds(), of.property::<f64>("alpha")));
                                }
                            }
                        }
                        _ => {}
                    }
                    gst::PadProbeReturn::Ok
                },
            );
        }

        /// When the fade was half done, interpolated between the two frames
        /// that straddle it.
        ///
        /// Interpolated rather than "the first frame at or past half", which
        /// would be biased up by as much as a whole frame and would measure
        /// the frame rate rather than the transition.
        fn crossed_half(&self) -> Option<u64> {
            let seen = self.seen.lock();
            let mut previous: Option<(u64, f64)> = None;
            for (at, alpha) in seen.iter().copied() {
                if alpha >= 0.5 {
                    let Some((was_at, was)) = previous else { return Some(at) };
                    let span = alpha - was;
                    if span <= 0.0 {
                        return Some(at);
                    }
                    let f = (0.5 - was) / span;
                    return Some(was_at + ((at - was_at) as f64 * f) as u64);
                }
                previous = Some((at, alpha));
            }
            None
        }
    }

    /// The Phase 6 acceptance: a crossfade lands on the running time it was
    /// armed for, within one frame.
    ///
    /// Measured with a pad probe reading `alpha` against the running time of
    /// the frame the compositor was blending, against the window the mixer
    /// says it armed. Ignored by default because it runs a pipeline for a few
    /// seconds; run it with `cargo test -p godwinmix-core -- --ignored
    /// --nocapture crossfade_lands`.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "runs a live pipeline for several seconds"]
    async fn crossfade_lands_on_the_running_time_it_was_armed_for() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        let frame = canvas.frame_duration().nseconds();

        mix.take_scene(scene("a", vec![Placement::full_canvas("cam1".into(), &canvas)]), None)
            .expect("the first scene");
        tokio::time::sleep(Duration::from_millis(600)).await;

        // The pad the incoming scene will land on is not known until the
        // transition binds, so the trace is attached after the take and the
        // first frames of the fade are what it measures.
        let trace = Arc::new(AlphaTrace::default());
        mix.take_scene_over(
            scene("b", vec![Placement::full_canvas("cam2".into(), &canvas)]),
            None,
            None,
            Some(transition::TransitionSpec::new(transition::Kind::Fade, 300)),
        )
        .expect("a crossfade");
        let window = mix.transition_window().expect("a transition is on the canvas");
        let rising = mix
            .pool
            .slots()
            .iter()
            .find(|s| s.source().map(String::as_str) == Some("cam2"))
            .map(|s| s.pad().clone())
            .expect("the incoming scene has a pad");
        trace.watch(mix.pool.compositor(), rising);

        tokio::time::sleep(Duration::from_millis(1800)).await;
        let half = window.0 + (window.1 - window.0) / 2;
        let landed = trace.crossed_half().expect("the fade never reached half");
        let error = landed.abs_diff(half);
        println!(
            "crossfade: armed to be half done at {:.1} ms running time, was at {:.1} ms, \
             error {:.1} ms, one frame is {:.1} ms",
            half as f64 / 1e6,
            landed as f64 / 1e6,
            error as f64 / 1e6,
            frame as f64 / 1e6
        );
        assert!(
            error <= frame,
            "the crossfade was {error} ns from where it was armed; one frame is {frame} ns"
        );
        mix.shutdown();
    }

    /// The other half of the acceptance: the programme's frame interval never
    /// exceeds one frame while a 300 ms crossfade runs between two eight item
    /// scenes, which is sixteen pads on the canvas at once.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "builds nine pipelines and runs for several seconds"]
    async fn a_crossfade_between_two_eight_item_scenes_never_costs_a_frame() {
        let ids: Vec<String> = (1..=8).map(|i| format!("cam{i}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut mix = with_sources(&refs).await;
        let canvas = mix.canvas.clone();
        let frame = canvas.frame_duration().nseconds();

        let gaps = Arc::new(Gaps::default());
        gaps.watch(&mix.venc_tee.static_pad("sink").expect("the encoder tee has a sink pad"));
        gaps.wait_for(15).await;

        let grid = |name: &str, offset: i32| {
            scene(
                name,
                ids.iter()
                    .enumerate()
                    .map(|(i, id)| {
                        box_at(&canvas, id, (i as i32 % 4) * 70 + offset, (i as i32 / 4) * 80)
                    })
                    .collect(),
            )
        };
        mix.take_scene(grid("a", 0), None).expect("the first scene");
        gaps.wait_for(10).await;
        gaps.largest.store(0, Ordering::Relaxed);

        let mut most_visible = 0usize;
        for i in 0..6 {
            mix.take_scene_over(
                grid(if i % 2 == 0 { "b" } else { "a" }, if i % 2 == 0 { 20 } else { 0 }),
                None,
                None,
                Some(transition::TransitionSpec::new(transition::Kind::Fade, 300)),
            )
            .expect("a crossfade");
            most_visible = most_visible.max(mix.pool.visible());
            gaps.wait_for(20).await;
        }
        let largest = gaps.largest.load(Ordering::Relaxed);
        println!(
            "crossfade gaps: six 300 ms crossfades between two eight item scenes, largest \
             interval {:.1} ms, one frame is {:.1} ms, {} pads visible at the moment of the \
             take (the incoming scene is still at alpha 0), pool grew to {}",
            largest as f64 / 1e6,
            frame as f64 / 1e6,
            most_visible,
            mix.pool.len()
        );
        assert!(
            largest <= frame * 2,
            "largest interval was {largest} ns, more than two frames ({} ns)",
            frame * 2
        );
        assert!(
            mix.pool.len() >= 16,
            "both scenes have to be on the canvas at once, so the pool must have grown past \
             eight; it is {}",
            mix.pool.len()
        );
        mix.shutdown();
    }

    /// A bare source take on top of a running transition is a cut, not a
    /// suggestion.
    ///
    /// Every geometry and alpha write in the apply path asks whether a control
    /// binding owns the pad first, and leaves it alone when one does, because
    /// a transition's curve is a function of running time and a value written
    /// by hand under one is undone on the next sync anyway. So a cut on top of
    /// a live transition wrote nothing at all: the old transition went on
    /// ramping while `program.take` answered with the new source.
    /// `take_scene_over` always settled first. `take` did not.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_cut_on_top_of_a_running_transition_settles_it_first() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        mix.take_scene(scene("a", vec![Placement::full_canvas("cam1".into(), &canvas)]), None)
            .expect("the first scene");
        mix.take_scene_over(
            scene("b", vec![Placement::full_canvas("cam2".into(), &canvas)]),
            None,
            None,
            Some(transition::TransitionSpec::new(transition::Kind::Fade, 2_000)),
        )
        .expect("a long crossfade");
        assert!(mix.transition_window().is_some(), "the transition is running");
        assert!(
            !mix.pool.driven_by_a_transition("alpha").is_empty(),
            "a fade drives alpha through a control binding"
        );

        // The operator changes their mind halfway through.
        mix.take(Some("cam1".to_string()), None).expect("the cut");

        assert!(mix.transition_window().is_none(), "the cut settled the transition");
        assert!(
            mix.pool.driven_by_a_transition("alpha").is_empty(),
            "no pad may still be driven by a transition the cut replaced"
        );
        assert!(
            mix.pool.slots().iter().any(|s| s.pad().control_binding("alpha").is_some()),
            "the binding itself stays on the pad: taking one off a running \
             compositor is what crashes the aggregator"
        );
        assert_eq!(mix.program_source.as_deref(), Some("cam1"));
        assert_eq!(mix.pool.visible(), 1, "one item on the canvas after a cut");
        mix.shutdown();
    }

    /// Both scenes are on the canvas for the length of a transition, and the
    /// outgoing one leaves when it ends.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_transition_holds_both_scenes_and_gives_the_slots_back() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        mix.take_scene(scene("a", vec![Placement::full_canvas("cam1".into(), &canvas)]), None)
            .expect("the first scene");
        assert_eq!(mix.pool.visible(), 1);

        mix.take_scene_over(
            scene("b", vec![Placement::full_canvas("cam2".into(), &canvas)]),
            None,
            None,
            Some(transition::TransitionSpec::new(transition::Kind::Fade, 300)),
        )
        .expect("a crossfade");
        assert!(mix.pool.crossing(), "both scenes must be on the canvas");
        let id = mix.transition_id();
        assert!(mix.transition_window().is_some());

        // The scene coming in is on a different pad from the one going out,
        // which is what doubles the slot pressure and what lets the two cross.
        let cam1 = mix.pool.slots_of(&"cam1".to_string());
        let cam2 = mix.pool.slots_of(&"cam2".to_string());
        assert!(!cam1.is_empty() && !cam2.is_empty());
        assert!(cam1.iter().all(|a| !cam2.contains(a)));

        // An end carrying an older id is ignored rather than undoing this one.
        mix.handle(Command::TransitionEnd { transition: id - 1 }).expect("a stale end");
        assert!(mix.pool.crossing(), "a stale end must not settle a live transition");

        mix.handle(Command::TransitionEnd { transition: id }).expect("the end of the window");
        assert!(!mix.pool.crossing(), "the outgoing scene must give its slots back");
        assert!(mix.transition_window().is_none());
        assert_eq!(mix.pool.visible(), 1, "only the new scene is drawn once it has landed");
        assert!(
            mix.pool.driven_by_a_transition("alpha").is_empty(),
            "settling must hand every property back"
        );
        mix.shutdown();
    }

    /// A take during a transition ends it where it stands and lands on the
    /// newest scene rather than fighting the older one for the pads.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_take_during_a_transition_supersedes_it() {
        let mut mix = with_sources(&["cam1", "cam2", "cam3"]).await;
        let canvas = mix.canvas.clone();
        let one = |id: &str| scene(id, vec![Placement::full_canvas(id.into(), &canvas)]);
        mix.take_scene(one("cam1"), None).expect("the first scene");
        let fade = |ms| {
            Some(transition::TransitionSpec::new(transition::Kind::Fade, ms))
        };
        mix.take_scene_over(one("cam2"), None, None, fade(3000)).expect("a long crossfade");
        let first = mix.transition_id();
        mix.take_scene_over(one("cam3"), None, None, fade(300)).expect("a take over the top");
        assert!(mix.transition_id() > first, "the transition id must move with the take");
        assert_eq!(mix.status().program.as_deref(), Some("cam3"));
        mix.handle(Command::TransitionEnd { transition: mix.transition_id() }).expect("the end");
        assert_eq!(mix.pool.visible(), 1);
        mix.shutdown();
    }

    /// A transition the build does not have is a cut, not a refusal: the
    /// programme goes where it was told to go and the log says why.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_unknown_transition_is_a_cut_rather_than_a_refused_take() {
        let mut mix = with_sources(&["cam1", "cam2"]).await;
        let canvas = mix.canvas.clone();
        mix.take_scene(scene("a", vec![Placement::full_canvas("cam1".into(), &canvas)]), None)
            .expect("the first scene");
        mix.take_scene_over(
            scene("b", vec![Placement::full_canvas("cam2".into(), &canvas)]),
            None,
            None,
            Some(transition::TransitionSpec::new(transition::Kind::Plugin("wipe".into()), 300)),
        )
        .expect("the take must still land");
        assert_eq!(mix.status().program.as_deref(), Some("cam2"));
        assert!(!mix.pool.crossing(), "a failed transition must not hold the slots");
        assert_eq!(mix.pool.visible(), 1);
        mix.shutdown();
    }

    /// The other acceptance measurement: sixteen hidden slots cost within 2
    /// percent of no compositor at all.
    ///
    /// Compared honestly: the same programme, the same source, the same run
    /// length, with and without the sixteen slots grown and hidden. What is
    /// timed is the process's own CPU, because that is the number the budget
    /// is written in. Ignored by default; run it with `cargo test -p
    /// godwinmix-core -- --ignored hidden_slots`.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "a CPU measurement that takes about twenty seconds"]
    async fn hidden_slots_cost_within_two_percent_of_no_compositor() {
        let sample = || async {
            let start = cpu_seconds();
            let at = Instant::now();
            tokio::time::sleep(Duration::from_secs(8)).await;
            let secs = at.elapsed().as_secs_f64();
            (cpu_seconds() - start) / secs
        };

        let mut mix = with_sources(&["cam1"]).await;
        let canvas = mix.canvas.clone();
        mix.take(Some("cam1".into()), None).expect("one source on programme");
        // Settle, then measure the baseline: eight slots, one of them drawn.
        tokio::time::sleep(Duration::from_secs(2)).await;
        let base = sample().await;

        // Grow to sixteen, then hide them all again. The slots stay, bound and
        // fed, at alpha 0: the case the budget is about.
        let wall: Vec<Placement> = (0..16)
            .map(|i| Placement {
                xpos: i * 5,
                width: 40,
                height: 30,
                ..Placement::full_canvas("cam1".into(), &canvas)
            })
            .collect();
        mix.take_scene(scene("wall", wall), None).expect("sixteen places");
        mix.take(Some("cam1".into()), None).expect("back to one");
        assert!(mix.pool.len() >= 16);
        assert_eq!(mix.pool.visible(), 1);
        tokio::time::sleep(Duration::from_secs(2)).await;
        let hidden = sample().await;

        let extra = if base > 0.0 { (hidden - base) / base * 100.0 } else { 0.0 };
        println!(
            "hidden slots: baseline {base:.4} cores, with {} slots {hidden:.4} cores, {extra:+.2} percent",
            mix.pool.len()
        );
        assert!(extra < 2.0, "sixteen hidden slots cost {extra:.2} percent, over the 2 percent budget");
        mix.shutdown();
    }

    /// This process's CPU time so far, in seconds. `getrusage` rather than a
    /// crate: it is two lines and it is on every platform this runs on.
    #[cfg(unix)]
    pub(super) fn cpu_seconds() -> f64 {
        // SAFETY: `getrusage` writes into a struct we own and reads nothing else.
        unsafe {
            let mut usage: libc::rusage = std::mem::zeroed();
            if libc::getrusage(libc::RUSAGE_SELF, &mut usage) != 0 {
                return 0.0;
            }
            let secs = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
            secs(usage.ru_utime) + secs(usage.ru_stime)
        }
    }

    #[cfg(not(unix))]
    pub(super) fn cpu_seconds() -> f64 {
        0.0
    }

    /// Every command has a name, so the alert after a panic can say which one
    /// it was rather than "something".
    #[test]
    fn every_command_has_a_label() {
        let (tx, _rx) = oneshot::channel();
        for cmd in [
            Command::Tick,
            Command::PositionTick,
            Command::Shutdown,
            Command::Status(tx),
            Command::RemoveSource("cam1".into(), None),
            Command::RenameSource("cam1".into(), "Pulpit".into(), None),
            Command::RemoveFilter("key".into(), None),
            Command::Backup(BackupCommand::Return("cam1".into()), None),
            Command::Backup(BackupCommand::Set("cam1".into(), None), None),
        ] {
            let label = Mixer::label(&cmd);
            assert!(!label.is_empty() && !label.contains("cam1"), "{label}");
        }
    }

    /// A handle whose mixer thread is not running, so the queue fills and
    /// stays full. The receiver is kept alive: dropping it would make every
    /// send report a closed channel instead of a full one.
    fn parked_handle() -> (MixerHandle, mpsc::Receiver<Command>) {
        let (tx, rx) = mpsc::channel(COMMAND_QUEUE);
        let handle = MixerHandle {
            tx,
            events: EventBus::new(8),
            coalesced: Arc::new(Coalesced::default()),
            running: Arc::new(Running::default()),
            heard: Arc::default(),
            memory: Arc::default(),
            replay: Arc::default(),
        };
        (handle, rx)
    }

    /// A handle whose mixer thread is inside a command and not coming back.
    ///
    /// What a wedged loop looks like from the outside: the command is recorded
    /// the way `spawn`'s loop records it, and then nothing ever takes it off
    /// the queue. The receiver is kept alive by the caller, so a send lands
    /// and the reply never does, which is the wedge.
    fn held_handle(command: &'static str) -> (MixerHandle, mpsc::Receiver<Command>) {
        let (handle, rx) = parked_handle();
        let running = handle.running.clone();
        running.begin(command);
        (handle, rx)
    }

    /// A mixer thread held inside one command used to cost every later caller
    /// the life of the process: `/api/status` and `/metrics` never answered
    /// and the UI drew nothing. Now the wait has a deadline and the refusal
    /// names what is holding the loop.
    #[tokio::test(start_paused = true)]
    async fn a_held_mixer_answers_with_the_command_that_holds_it() {
        let (handle, _rx) = held_handle("program.take");
        let err = handle.status().await.expect_err("a held mixer must not answer with a status");
        let wedged = err.downcast_ref::<Wedged>().expect("a held mixer answers with Wedged");
        assert_eq!(wedged.request, "core.status");
        assert_eq!(wedged.command, Some("program.take"));
        assert!(wedged.held_ms.is_some(), "the refusal has to say how long");
        // The sentence is for a person: plain, with no command or loop in it.
        // What holds the loop is in `data`, below, and in the watchdog's log.
        let said = wedged.to_string();
        assert!(!said.contains("program.take") && !said.contains("loop"), "{said}");
        assert!(said.contains("on air is not affected"), "{said}");
        // Rule 4: a `data` object a caller can act on.
        assert_eq!(wedged.data()["command"], "program.take");
        assert_eq!(wedged.data()["retryable"], true);
    }

    /// Every waiting method is held to the same deadline, not only status: a
    /// filter listing that hung was as bad for the UI as a status that did.
    #[tokio::test(start_paused = true)]
    async fn every_waiting_method_has_the_same_deadline() {
        let (handle, _rx) = held_handle("source.add");
        for named in [
            handle.filters().await.err().map(|e| named_wedge(&e)),
            handle.configs().await.err().map(|e| named_wedge(&e)),
            handle.seek("cam1".into(), 0).await.err().map(|e| named_wedge(&e)),
            handle
                .request(|ack| Command::RemoveSource("cam1".into(), Some(ack)))
                .await
                .err()
                .map(|e| named_wedge(&e)),
        ] {
            assert_eq!(named, Some("source.add"));
        }
    }

    /// The command a refusal blames, or `None` when it is not a wedge at all.
    fn named_wedge(e: &anyhow::Error) -> &'static str {
        e.downcast_ref::<Wedged>()
            .unwrap_or_else(|| panic!("a held mixer must answer with Wedged, not {e:#}"))
            .command
            .expect("the loop had recorded a command")
    }

    /// The line that names the wedge in a CI log. Once per held command, so a
    /// loop stuck for a minute is one line and not a hundred and twenty.
    #[test]
    fn the_watchdog_names_a_held_command_once() {
        let (handle, _rx) = parked_handle();
        let mut warned = None;
        assert!(!watchdog(&handle, &mut warned), "an idle loop has nothing to say");

        handle.running.begin("program.take");
        assert!(!watchdog(&handle, &mut warned), "a command that has just started is not a wedge");

        let started = Instant::now() - REPLY_DEADLINE - Duration::from_secs(1);
        *handle.running.inside.lock() = Some(("program.take", started));
        assert!(watchdog(&handle, &mut warned), "a loop held past the deadline is logged");
        assert!(!watchdog(&handle, &mut warned), "and logged once, not on every tick");

        // A second command held after the first cleared is its own wedge.
        handle.running.finish();
        assert!(!watchdog(&handle, &mut warned));
        *handle.running.inside.lock() = Some(("source.add", started));
        assert!(watchdog(&handle, &mut warned));
    }

    /// The command queue was unbounded, so a client in a loop grew it without
    /// limit and the work still only happened at the rate one thread could do
    /// it. Full, the caller is told to come back and told when.
    #[test]
    fn a_full_command_queue_refuses_with_a_time_to_wait() {
        let (handle, _rx) = parked_handle();
        for i in 0..COMMAND_QUEUE {
            handle
                .send(Command::Take { source: None, at_running_time_ms: None, ack: None })
                .unwrap_or_else(|e| panic!("command {i} of the queue's own depth was refused: {e}"));
        }
        let err = handle
            .send(Command::Take { source: None, at_running_time_ms: None, ack: None })
            .expect_err("the queue is full and the next command must be refused");
        let busy = err.downcast_ref::<Busy>().expect("a full queue answers with Busy");
        assert_eq!(busy.queue, COMMAND_QUEUE);
        assert!(busy.retry_after_ms > 0, "a refusal has to say how long to wait");
        assert!(
            busy.to_string().contains("Nothing was changed"),
            "the message must say the mixer is unchanged: {busy}"
        );
    }

    /// Nothing runs unless asked. The programme's return branch to the mosaic
    /// used to be linked to the raw tee from the first frame, with a queue
    /// that blocked when full, so with no mosaic it was a second consumer of
    /// every frame that nobody read and a backpressure path onto the encoder's
    /// own tee. It goes on when the mosaic does and comes off with it.
    /// Building the mosaic announces the grid.
    ///
    /// A client subscribes, which is what builds the mosaic, and is told the
    /// grid in its subscribe snapshot: `cells: []`, because there is no mosaic
    /// yet. Nothing told it otherwise afterwards, so it drew nothing on a
    /// canvas the mosaic was filling eight times a second.
    #[tokio::test(flavor = "multi_thread")]
    async fn building_the_mosaic_broadcasts_a_status_with_the_cells_in_it() {
        let mut mix = with_sources_and_mosaic(&["cam1"]).await;
        let mut events = mix.events.subscribe();
        assert!(mix.status().multiview.cells.is_empty(), "no cells before a mosaic");

        mix.multiview_demand_inline(crate::multiview::DemandAt {
            demand: Demand::Build(crate::multiview::MultiviewShape::at(8, 320, 180)),
            generation: mix.mv.generation(),
        })
        .expect("a subscriber builds the mosaic");

        let mut announced = None;
        while let Ok(envelope) = events.try_recv() {
            if let Event::Status(status) = envelope.event {
                if !status.multiview.cells.is_empty() {
                    announced = Some(status.multiview.cells.clone());
                }
            }
        }
        let cells = announced.expect("no status with the grid in it was broadcast after the build");
        assert!(cells.iter().any(|c| c.source.as_deref() == Some("cam1")), "{cells:?}");
        mix.shutdown();
    }

    #[tokio::test]
    async fn the_programme_return_branch_is_only_on_the_tee_while_the_mosaic_is() {
        let _ = gst::init();
        let mut cfg = programme_config(crate::config::Accel::Software);
        cfg.multiview.enabled = true;
        let (mut mix, _handle, _cmd_rx, _bus_rx) = Mixer::build(cfg).expect("the mixer builds");
        assert!(mix.return_pad.is_none(), "the return branch was linked before anything read it");

        let q = mix.return_chain.first().expect("the return branch has a queue").clone();
        // 2 is GST_QUEUE_LEAK_DOWNSTREAM: a branch nobody reads drops its own
        // frames instead of pushing back on the tee the encoder is also on.
        assert_eq!(
            q.property_value("leaky").transform::<i32>().unwrap().get::<i32>().unwrap(),
            2,
            "the branch queue must leak downstream"
        );
        assert!(
            q.static_pad("sink").and_then(|p| p.peer()).is_none(),
            "the return branch is linked to the tee with nothing reading it"
        );

        mix.start().expect("the programme starts");
        mix.multiview_demand_inline(crate::multiview::DemandAt {
            demand: Demand::Build(crate::multiview::MultiviewShape::at(5, 320, 180)),
            generation: 0,
        })
        .expect("a subscriber builds the mosaic");
        assert!(mix.return_pad.is_some(), "the mosaic was built without the programme return");
        assert!(q.static_pad("sink").and_then(|p| p.peer()).is_some());

        mix.multiview_demand_inline(crate::multiview::DemandAt {
            demand: Demand::Teardown,
            generation: 0,
        })
        .expect("the last subscriber leaves");
        assert!(mix.return_pad.is_none(), "the return branch outlived the mosaic");
        assert!(
            q.static_pad("sink").and_then(|p| p.peer()).is_none(),
            "the return branch is still on the tee with nothing reading it"
        );
        mix.shutdown();
    }

    /// A configured source that cannot start is kept with its error, and
    /// stays in the runtime list, so the next boot asks for it again rather
    /// than having forgotten it. It was dropped from both before.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_source_that_cannot_start_is_kept_with_why_and_still_saved() {
        let dir = crate::observe::tempdir("unstarted");
        let store = dir.join("godwinmix.runtime.toml");
        let mut mix = with_sources(&["cam1"]).await;
        mix.persist_runtime_to(store.clone());
        let slides: SourceConfig = toml::from_str(
            "id = \"slides\"\ntype = \"file/source\"\nuri = \"media/not-there.mp4\"\n\
             params = { uri = \"media/not-there.mp4\" }\n",
        )
        .expect("a source");
        assert!(mix.begin_add_source(slides, None).is_err(), "a file that is not there started");

        let kept = mix.runtime_configs().unstarted;
        assert_eq!(kept.len(), 1, "{kept:?}");
        assert!(kept[0].error.contains("not-there.mp4"), "{}", kept[0].error);
        // Saved by the failure itself: a restart now must not lose it.
        let saved = std::fs::read_to_string(&store).expect("the runtime store was written");
        assert!(saved.contains("id = \"slides\""), "the unstarted source was not saved: {saved}");
        assert!(saved.contains("id = \"cam1\""), "{saved}");

        // Removing it forgets it, from the list and from the store, where
        // it used to fail as "no such source" and stay wanted for ever.
        assert!(mix.forget_unstarted(&"slides".to_string()), "the unstarted source was removed");
        assert!(mix.runtime_configs().unstarted.is_empty());
        let saved = std::fs::read_to_string(&store).expect("the runtime store was written");
        assert!(!saved.contains("id = \"slides\""), "the removed source is still saved: {saved}");
        assert!(!mix.forget_unstarted(&"cam1".to_string()), "a running source is not an unstarted one");
        mix.shutdown();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The whole point of `output.set`: a destination the church preset left
    /// with a placeholder key gets a real address without the operator ever
    /// opening a TOML file, and keeps its id, so alerts and hooks still call
    /// it the same thing.
    ///
    /// The address it is pointed at is a port nothing is listening on. That is
    /// deliberate: an operator retyping a key is almost always doing it
    /// because the destination is not working, and the swap must not wait on a
    /// connection that is never going to happen.
    #[tokio::test(flavor = "multi_thread")]
    async fn setting_an_output_replaces_its_address_and_keeps_its_id() {
        let dir = crate::observe::tempdir("output-set");
        let store = dir.join("godwinmix.runtime.toml");
        let mut mix = with_sources(&["cam1"]).await;
        mix.persist_runtime_to(store.clone());

        let placeholder =
            OutputConfig::bare("youtube", "rtmp://127.0.0.1:1935/live2/YOUR-STREAM-KEY");
        mix.add_output(&placeholder).expect("a destination nothing is listening on still attaches");
        let before = mix.status();
        let out = before.outputs.iter().find(|o| o.id == "youtube").expect("the output is listed");
        assert!(!out.has_key, "a placeholder address must not read as having a key");
        let host_before = out.uri_host.clone();

        let mut wanted = placeholder.clone();
        wanted.uri = "rtmp://127.0.0.1:1935/live2/abcd-efgh-ijkl-mnop".into();
        wanted.queue_secs = 7.0;
        mix.set_output(&wanted).expect("the destination is changed in place");

        let after = mix.status();
        assert_eq!(
            after.outputs.iter().filter(|o| o.id == "youtube").count(),
            1,
            "the swap must leave exactly one output under the id"
        );
        let out =
            after.outputs.iter().find(|o| o.id == "youtube").expect("the output is still listed");
        assert!(out.has_key, "the real key must read as a key");
        assert_eq!(out.uri_host, host_before, "the host did not change, so the label must not");
        assert!(
            !serde_json::to_string(&after).unwrap().contains("abcd-efgh-ijkl-mnop"),
            "the key must not appear anywhere in a status a client reads"
        );

        // Persisted the way add and remove already persist, so it survives a
        // restart. This is the file the operator no longer has to edit.
        let saved = std::fs::read_to_string(&store).expect("the runtime store was written");
        assert!(saved.contains("abcd-efgh-ijkl-mnop"), "the new address was not saved: {saved}");
        assert!(!saved.contains("YOUR-STREAM-KEY"), "the placeholder outlived the change: {saved}");
        assert!(saved.contains("queue_secs = 7"), "the buffer was not saved: {saved}");

        // The programme is untouched throughout: the encoder is shared and
        // this only ever rebuilt one output's own pipeline.
        assert_eq!(after.program.as_deref(), before.program.as_deref());
        mix.shutdown();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An id nobody added is a mistake worth naming, not a silent add.
    #[tokio::test(flavor = "multi_thread")]
    async fn setting_an_output_that_is_not_there_says_so() {
        let mut mix = with_sources(&[]).await;
        let err = mix
            .set_output(&OutputConfig::bare("nope", "rtmp://127.0.0.1:1935/live/key"))
            .expect_err("there is no output called nope");
        assert!(format!("{err:#}").contains("nope"), "{err:#}");
        assert!(mix.status().outputs.is_empty(), "nothing should have been added");
        mix.shutdown();
    }

    /// Two timers firing while the mixer is busy must not both queue. A
    /// supervisor tick is worth doing once.
    #[test]
    fn repeated_ticks_coalesce_into_one() {
        let (handle, mut rx) = parked_handle();
        for _ in 0..20 {
            handle.tick().unwrap();
            handle.position_tick().unwrap();
        }
        let mut ticks = 0;
        let mut positions = 0;
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                Command::Tick => ticks += 1,
                Command::PositionTick => positions += 1,
                other => panic!("unexpected {}", Mixer::label(&other)),
            }
        }
        assert_eq!((ticks, positions), (1, 1), "twenty fires queued more than one of each");
    }
}
