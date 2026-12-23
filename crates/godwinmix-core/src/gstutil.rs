//! Small helpers over gstreamer-rs.
//!
//! Nothing here is clever. It exists so that the pipeline modules read as a
//! description of the graph rather than as a wall of error handling.

use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tracing::{debug, error, warn};

pub mod backstop;
pub mod decode_time;
pub mod flv_wrap;

pub fn make(factory: &str, name: &str) -> Result<gst::Element> {
    gst::ElementFactory::make(factory)
        .name(name)
        .build()
        .with_context(|| format!("creating element {factory} (named {name})"))
}

/// Wake everything parked on the chain below `sink`.
///
/// `FLUSH_START` is the one event that reaches a streaming thread which is
/// already inside something: it is not serialized, so sending it needs no
/// stream lock, and every queue and aggregator below sees it at once. A queue
/// that gets it sets its flow to flushing and signals the condition a
/// serialized query is waiting on; an aggregator pad that gets it stops
/// waiting for the compositor to reach the buffer it is holding.
///
/// That matters because a pad only changes state when its streaming thread is
/// out of it. `gst_pad_set_active(pad, FALSE)` takes the pad's stream lock
/// before the element's own deactivate function runs, so a thread parked
/// inside a serialized query on that pad holds the state change off for as
/// long as the query takes, which can be forever. Flushing first is what
/// bounds it.
pub fn wake_chain(sink: &gst::Pad) {
    sink.send_event(gst::event::FlushStart::new());
}

/// Put a chain back after [`wake_chain`], keeping its running time.
///
/// `reset_time` is false on purpose: the rest of the graph is still on air and
/// a chain that came back with a fresh running time would draw its first frame
/// at the wrong place on the programme's timeline.
pub fn resume_chain(sink: &gst::Pad) {
    sink.send_event(gst::event::FlushStop::new(false));
}

/// [`wake_chain`] for the chain below a src pad, pushed out of that pad
/// rather than sent into the pad below it.
///
/// The difference is the src pad's own memory. A flush stop takes the segment
/// off every pad it passes, and a src pad that a flush went past knows it has
/// to send its segment again. One that a flush went around, because it was
/// sent straight into the pad below, still believes the pad below has the
/// segment, and if the same segment comes back it is not sent: the next frame
/// arrives with no segment in front of it. See `mixer::slot_guard`.
pub fn wake_below(src: &gst::Pad) {
    src.push_event(gst::event::FlushStart::new());
}

/// [`resume_chain`] for the chain below a src pad, as [`wake_below`] is for
/// [`wake_chain`].
pub fn resume_below(src: &gst::Pad) {
    src.push_event(gst::event::FlushStop::new(false));
}

/// How long [`after_next_frame`] waits for a compositor that is not pushing.
pub const FRAME_BARRIER: Duration = Duration::from_millis(150);

/// Wait until a compositor has pushed one more frame, so a flush stop can be
/// sent into one of its pads without freeing a frame under its scaler threads.
///
/// `compositor` converts each pad's frame on a pool of worker threads, started
/// for every pad and then waited for, once per output frame. The wait is
/// skipped for a pad with no buffer, and a `FLUSH_STOP` arriving on a pad
/// clears that pad's buffer from the sender's thread with no lock held
/// (`_flush_pad` in gstvideoaggregator.c, GStreamer 1.28). Land it between the
/// start and the wait and the compositor blends and frees the converted frame
/// while the workers are still writing it. That was a segfault in
/// `video_scale_h_ntap_u8` about once in eighty source removals on this Mac,
/// 2026-09-21, and a segfault is the programme stopping.
///
/// A frame pushed after a point in time proves every conversion begun before
/// it has been waited for. So a caller that first makes the pad one the
/// compositor does not convert (alpha 0) and then calls this has closed the
/// race.
///
/// `Input::restart` ends a flush across the proxy into slots that are on air,
/// which cannot be hidden, and its flush stop has to follow the restart at
/// once. That one is kept away from the compositor altogether: see
/// [`stop_flushes_here`].
///
/// The probe only signals. It never holds the streaming thread, and it is
/// there for one frame. Answers false when no frame came, which is a
/// compositor that is not running and so has nothing in flight either.
pub fn after_next_frame(compositor_pad: &gst::Pad) -> bool {
    let Some(comp) = compositor_pad.parent_element() else { return false };
    if comp.current_state() != gst::State::Playing {
        return false;
    }
    let Some(src) = comp.static_pad("src") else { return false };
    let (tx, rx) = sync_channel::<()>(1);
    let Some(probe) = src.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        let _ = tx.try_send(());
        gst::PadProbeReturn::Ok
    }) else {
        return false;
    };
    let pushed = rx.recv_timeout(FRAME_BARRIER).is_ok();
    src.remove_probe(probe);
    pushed
}

/// A graph step that held its caller for longer than this is worth a line.
///
/// Two hundred milliseconds is six frames at 30 fps: long enough that no
/// ordinary pad relink reaches it, short enough that a step on its way to
/// seconds is named the first time it slips.
pub const SLOW_STEP_MS: u64 = 200;

/// Time one step of a graph change and say so when it was slow.
///
/// The mixer command loop answers nothing while it is inside a command, so a
/// step that costs seconds is the whole of a wedge report and the only
/// question worth asking is which step it was. Warn level on purpose: the soak
/// reads the core's log at the default filter, and a debug line there would be
/// invisible exactly when it is needed.
#[macro_export]
macro_rules! slow_step {
    ($what:expr, $who:expr, $body:expr) => {{
        let at = std::time::Instant::now();
        let out = $body;
        let ms = at.elapsed().as_millis() as u64;
        if ms >= $crate::gstutil::SLOW_STEP_MS {
            tracing::warn!(step = $what, on = %$who, ms, "a graph step held its caller");
        }
        out
    }};
}

/// Whether elements from `factory` have a property called `prop`, read off
/// the element class so nothing has to be made to find out.
pub fn factory_has_property(factory: &str, prop: &str) -> bool {
    let Some(factory) = gst::ElementFactory::find(factory) else {
        return false;
    };
    let Ok(factory) = factory.load() else {
        return false;
    };
    let t = factory.element_type();
    t.is_valid()
        && glib::Class::<glib::Object>::from_type(t)
            .is_some_and(|class| class.find_property(prop).is_some())
}

/// Build an aggregator (`compositor`, `audiomixer`) that keeps producing
/// output even when no live source is linked upstream.
///
/// `force-live` is construct-only, so it has to be passed to the builder. This
/// single property is what guarantees the program encoder is never starved: a
/// mixer with every input dead still emits black and silence on schedule, and
/// the outgoing stream carries on.
///
/// GStreamer added `force-live` in 1.22. Ubuntu 22.04 has 1.20, and there the
/// builder panicked on the unknown property before any fallback could run, so
/// the server archive crash looped at startup. The property is now looked up
/// first. Without it the aggregator is built plain, and it is live as soon as
/// one live source feeds it, which every caller arranges: the programme has
/// its slate and silence, a bus its silence, the preview its backdrop, and
/// the mosaic and a group get a [`live_backdrop`] when [`is_force_live`] says
/// they need one.
pub fn make_live_aggregator(factory: &str, name: &str) -> Result<gst::Element> {
    build_aggregator(factory, name, factory_has_property(factory, "force-live"))
}

fn build_aggregator(factory: &str, name: &str, force_live: bool) -> Result<gst::Element> {
    if !force_live {
        warn_once_without_force_live(factory);
        return make(factory, name);
    }
    gst::ElementFactory::make(factory)
        .name(name)
        .property("force-live", true)
        .build()
        .with_context(|| format!("creating element {factory} (named {name}) with force-live"))
}

/// Said once per factory, not once per element: the mosaic and every group
/// build one, and the reason is the same each time.
fn warn_once_without_force_live(factory: &str) {
    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if said.iter().any(|f| f == factory) {
        return;
    }
    said.push(factory.to_string());
    warn!(
        factory,
        gstreamer = %gst::version_string(),
        "this GStreamer has no force-live (it came in 1.22), so the aggregator is built plain and kept live by a live source in front of it"
    );
}

/// Whether `agg` was built with `force-live` on, so it keeps time with
/// nothing feeding it. False on GStreamer 1.20, where a caller whose inputs
/// may all be absent adds a [`live_backdrop`].
pub fn is_force_live(agg: &gst::Element) -> bool {
    agg.find_property("force-live").is_some() && agg.property::<bool>("force-live")
}

/// A live pad that is always feeding a compositor, so it keeps its own
/// schedule whatever its other pads do.
///
/// A plain aggregator decides it is live by asking upstream, so with no live
/// source behind any pad it waits for data on all of them and never times
/// out. And on 1.24 even a `force-live` one with `start-time-selection=first`
/// waits for a first buffer before it starts (see the preview). One live pad
/// that always feeds fixes both, because the first buffer arrives within a
/// frame of the branch coming up and the start time comes with it.
///
/// Sixteen pixels square at zero alpha: never drawn, never scaled, and about
/// four hundred bytes a frame at `fps`. Added to `bin` and linked, not
/// started; the caller brings the returned elements up with the rest, and
/// stops them before it takes the compositor away, since a live source with
/// nothing downstream posts a stream error.
pub fn live_backdrop(
    bin: &gst::Bin,
    comp: &gst::Element,
    name: &str,
    fps: gst::Fraction,
) -> Result<Vec<gst::Element>> {
    let src = make("videotestsrc", name)?;
    src.set_property_from_str("pattern", "black");
    crate::probe::set_bool(&src, "is-live", true);
    let caps = capsfilter(
        &format!("{name}-caps"),
        &crate::caps::CanvasCaps::video_at(16, 16, fps),
    )?;
    bin.add_many([&src, &caps]).context("adding a compositor backdrop")?;
    src.link(&caps).context("linking a compositor backdrop")?;
    let pad = comp
        .request_pad_simple("sink_%u")
        .context("the compositor refused the backdrop a pad")?;
    pad.set_property("alpha", 0.0f64);
    pad.set_property("zorder", 0u32);
    caps.static_pad("src")
        .context("the backdrop has no src pad")?
        .link(&pad)
        .context("linking the backdrop into the compositor")?;
    Ok(vec![src, caps])
}

/// Keep a hardware decoder away from a still JPEG. On a Mac the core ranks
/// `vtdec_hw` above everything, and GStreamer 1.28 lets it take
/// `image/jpeg`, where it reports "no valid frames" for an ordinary JPEG and
/// the picture never arrives: a gallery card stayed blank and a JPEG
/// background never reached the canvas. `jpegdec` decodes it in software in
/// a few milliseconds. For `decodebin` and `uridecodebin` alike.
pub fn software_jpeg(decode: &gst::Element) {
    decode.connect("autoplug-select", false, |args| {
        let caps = args[2].get::<gst::Caps>().ok()?;
        let factory = args[3].get::<gst::ElementFactory>().ok()?;
        let jpeg = caps.structure(0).is_some_and(|s| s.name() == "image/jpeg");
        let hardware = factory.klass().contains("Hardware") || factory.name().starts_with("vtdec");
        let result = gst::glib::Type::from_name("GstAutoplugSelectResult").and_then(gst::glib::EnumClass::with_type)?;
        result.to_value(if jpeg && hardware { 2 } else { 0 })
    });
}

pub fn capsfilter(name: &str, caps: &gst::Caps) -> Result<gst::Element> {
    let el = make("capsfilter", name)?;
    el.set_property("caps", caps);
    Ok(el)
}

/// A queue sized in time, with a byte and buffer backstop behind it.
///
/// `leaky` matters a great deal on the output path. Every output hangs off a
/// shared tee, so a queue that blocks when full would apply backpressure to the
/// encoder and stall *every* output, not just the slow one. Leaking downstream
/// keeps one bad destination from taking the others with it.
///
/// The time limit is the one that binds while timestamps are sane. The
/// backstop binds when they stop counting, which a time limit alone cannot
/// see, and that is what let a show reach 11.8 GB. See `gstutil::backstop`.
pub fn queue_time(name: &str, seconds: f64, leaky: bool) -> Result<gst::Element> {
    let el = timed_queue(name, seconds, leaky)?;
    backstop::report(&el);
    Ok(el)
}

/// The queue `queue_time` builds, without the log line when its backstop is
/// reached. A preview queue is two buffers deep on purpose and reaches that
/// limit all the time.
fn timed_queue(name: &str, seconds: f64, leaky: bool) -> Result<gst::Element> {
    let el = make("queue", name)?;
    el.set_property("max-size-time", (seconds * 1e9) as u64);
    backstop::fit(&el, seconds);
    el.set_property_from_str("leaky", if leaky { "downstream" } else { "no" });
    Ok(el)
}

/// Keep a branch joined to a running tee from asking everything above the tee
/// to negotiate again. Put on the tee's request pad before it is linked.
///
/// Linking a pad sends a reconfigure upstream. The tee passes it on, and the
/// decoder above answers it by asking the allocation question again, down
/// every branch of the tee. That question is serialized: it waits in each
/// queue until everything ahead of it has gone. A clip keeps its programme
/// branch two or three seconds ahead of the clock, so the decoder stood that
/// long waiting for the answer, the programme drained, and the source was
/// judged stalled whenever the mosaic or the preview gave it a tile. A user on
/// a Windows laptop saw it about three seconds after every take of a file.
///
/// Nothing above the tee has anything to negotiate for such a branch: the
/// tee's caps are the canvas caps, fixed by the capsfilter above it, and a
/// branch that scales or converts does so inside itself. The branch still
/// negotiates within itself, because the reconfigure is stopped only where it
/// would leave the branch.
pub fn hold_reconfigure(pad: &gst::Pad) {
    pad.add_probe(gst::PadProbeType::EVENT_UPSTREAM, |_, info| match &info.data {
        Some(gst::PadProbeData::Event(e)) if e.type_() == gst::EventType::Reconfigure => gst::PadProbeReturn::Drop,
        _ => gst::PadProbeReturn::Ok,
    });
}

/// A short queue used purely to give a branch its own streaming thread.
pub fn queue_thread(name: &str) -> Result<gst::Element> {
    queue_time(name, 1.0, false)
}

/// The queue at the head of a preview branch: two buffers deep and leaky.
///
/// Every preview branch hangs off a tee that the programme also hangs off: the
/// thumbnail end hangs off a source's `vtee` beside that source's programme
/// branch, and the programme return hangs off `vraw-tee` beside the encoder.
/// A queue that blocks when full therefore reaches back through the tee and
/// stops the programme, because a tee pushes to its pads one after another on
/// the one upstream thread and a blocked pad holds all of them.
///
/// That is not theoretical. A mosaic being torn down or rebuilt stops reading
/// its `proxysrc`s; a second later the thumbnail queue was full; the source's
/// tee blocked; the liveness probe on the programme proxy saw nothing; and the
/// supervisor judged a perfectly healthy `test://` source stalled and restarted
/// it, over and over. On the programme return the same backpressure reaches the
/// compositor itself.
///
/// A late preview frame is worth nothing to anybody, so the newest wins and the
/// rest go. This is the same reasoning as the output feed queues, applied to
/// the other side of the mixer.
pub fn queue_preview(name: &str) -> Result<gst::Element> {
    let queue = timed_queue(name, 1.0, true)?;
    // Full canvas frames reach this queue before the thumbnail scaler.
    // A second at 1080p can retain hundreds of MB for one hidden preview.
    // Two pending frames cover handoff jitter without retaining stale video.
    queue.set_property("max-size-buffers", 2u32);
    Ok(queue)
}

/// A preview queue that holds `seconds` rather than two frames: leaky like
/// [`queue_preview`], so it never blocks the tee above it, with the byte and
/// buffer backstop sized for that time. For thumbnails already scaled down,
/// whose frames may arrive well before they are due (`multiview::early`).
pub fn queue_preview_holding(name: &str, seconds: f64) -> Result<gst::Element> {
    timed_queue(name, seconds, true)
}

/// Current fill level of a queue, in seconds.
pub fn queue_level_secs(q: &gst::Element) -> f64 {
    q.property::<u64>("current-level-time") as f64 / 1e9
}

/// What happened to a timed out `with_pad_blocked`.
///
/// The distinction is the whole point of the type. A pad that never went idle
/// means nothing ran and nothing changed, so the caller can refuse the request
/// and leave the pipeline exactly as it found it. A closure that started and
/// has not come back means the pipeline is mid relink and the caller must not
/// assume either shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockTimeout {
    /// The pad never reached an idle point. The work was cancelled before it
    /// could run and the pipeline is untouched.
    Cancelled,
    /// The work had already begun when the wait ran out. It will finish on the
    /// streaming thread; the pipeline is in neither the old shape nor the new.
    AlreadyRunning,
}

impl std::fmt::Display for BlockTimeout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => write!(
                f,
                "the pad never reached an idle point, so the change was cancelled and \
                 nothing in the pipeline was touched. Try again"
            ),
            Self::AlreadyRunning => write!(
                f,
                "the change had already started on the streaming thread when the wait ran \
                 out. Read the pipeline back before deciding what to do"
            ),
        }
    }
}

impl std::error::Error for BlockTimeout {}

/// Probe states. The closure and the caller race for `IDLE`: whoever wins
/// decides whether the work runs at all.
const BLOCK_IDLE: u8 = 0;
const BLOCK_RUNNING: u8 = 1;
const BLOCK_DONE: u8 = 2;
const BLOCK_CANCELLED: u8 = 3;

/// How long to keep waiting once the closure is known to have started.
///
/// A relink that has begun cannot be abandoned: the pad's peer may already be
/// gone. Waiting a little longer is the only thing that can end well.
const BLOCK_GRACE: Duration = Duration::from_secs(2);

/// Run `f` while `pad` is blocked, then unblock.
///
/// This is the standard GStreamer idiom for relinking a live pipeline: install
/// an IDLE probe, do the work inside the callback at a point where no buffer is
/// in flight, and remove the probe to resume. The work must happen inside the
/// callback. Unblocking a pad whose peer has been removed makes the upstream
/// queue fail with `not-linked`, which is why relinking cannot be deferred.
///
/// The probe id is kept. Without it a timed out call left the probe installed,
/// and a pad that went idle a minute later ran the closure and rewired the
/// pipeline long after the caller had been told the change failed and had moved
/// on. The caller's request is cancelled here, under the same atomic the
/// closure checks, so a late probe finds the work already claimed and does
/// nothing.
pub fn with_pad_blocked<F>(pad: &gst::Pad, timeout: Duration, f: F) -> Result<()>
where
    F: FnOnce() + Send + 'static,
{
    let (tx, rx) = sync_channel::<()>(1);
    let cell = Mutex::new(Some(f));
    let state = Arc::new(AtomicU8::new(BLOCK_IDLE));
    let claim = state.clone();

    // A `None` return is not a failure. It means the pad was already idle, so
    // the callback ran inline on this thread and removed itself before
    // `add_probe` returned. Either way the channel tells us the work is done.
    let id = pad.add_probe(gst::PadProbeType::IDLE, move |_pad, _info| {
        // Whoever claims IDLE owns the work. A caller that gave up has already
        // written CANCELLED here, so this leaves without touching anything.
        if claim
            .compare_exchange(BLOCK_IDLE, BLOCK_RUNNING, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            if let Some(f) = cell.lock().expect("probe mutex poisoned").take() {
                f();
            }
            claim.store(BLOCK_DONE, Ordering::SeqCst);
            let _ = tx.send(());
        }
        gst::PadProbeReturn::Remove
    });

    let waited = std::time::Instant::now();
    if rx.recv_timeout(timeout).is_ok() {
        crate::observe::laps::mark("pad block");
        let ms = waited.elapsed().as_millis() as u64;
        if ms >= SLOW_STEP_MS {
            warn!(pad = %pad.name(), ms, "a pad took its time reaching an idle point");
        }
        return Ok(());
    }
    warn!(
        pad = %pad.name(),
        ms = waited.elapsed().as_millis() as u64,
        "a pad never reached an idle point inside the wait"
    );

    if state
        .compare_exchange(BLOCK_IDLE, BLOCK_CANCELLED, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        if let Some(id) = id {
            pad.remove_probe(id);
        }
        return Err(BlockTimeout::Cancelled)
            .with_context(|| format!("blocking {} to change the pipeline", pad.name()));
    }

    // The closure is on the streaming thread with the pad's peer possibly
    // already unlinked. Give it the grace period before saying so.
    if rx.recv_timeout(BLOCK_GRACE).is_ok() {
        return Ok(());
    }
    Err(BlockTimeout::AlreadyRunning)
        .with_context(|| format!("blocking {} to change the pipeline", pad.name()))
}

/// Ask the encoder upstream of `pad` for an immediate keyframe.
///
/// Called right after an output reconnects. Without it the new RTMP connection
/// carries nothing decodable until the next scheduled keyframe, which at a two
/// second GOP means up to two seconds of black for anyone joining.
/// `pad` must be a **src** pad. `gst_pad_send_event` on a src pad travels
/// upstream; on a sink pad it would travel downstream and be rejected, which
/// GStreamer reports only as a runtime warning.
pub fn force_keyframe(pad: &gst::Pad) {
    debug_assert_eq!(
        pad.direction(),
        gst::PadDirection::Src,
        "force_keyframe needs a src pad so the event travels upstream"
    );
    if pad.direction() != gst::PadDirection::Src {
        error!(pad = %pad.name(), "refusing to send a force-keyframe event on a sink pad");
        return;
    }
    let event = gstreamer_video::UpstreamForceKeyUnitEvent::builder()
        .all_headers(true)
        .build();
    if !pad.send_event(event) {
        warn!(pad = %pad.name(), "force-keyframe event was not handled upstream");
    }
}

/// Answer latency queries at this proxy source instead of letting them cross
/// into the pipeline behind it.
///
/// A latency query travels upstream from the mixers, and
/// `gst_pad_query_latency_default` (gstpad.c) fails the whole query if any one
/// sink pad that has a peer cannot answer. Every source branch of the
/// programme's compositor and audio mixer leads, through `proxysrc`, into a
/// separate input pipeline, and that pipeline is regularly in no state to
/// answer: while it is being built, while it is being torn down, and for the
/// whole of `FREEZE_HOLD` when a rebuilt source's branch is kept in the
/// programme with its last frame while its pipeline is stopped.
///
/// One such branch fails the query for the whole programme, and the damage is
/// not the failure itself but what the aggregator does with it. In
/// `gst_aggregator_query_latency_unlocked` (gstaggregator.c) the
/// `min-upstream-latency` this mixer sets deliberately, so that a source
/// attaching later cannot force a pipeline-wide latency recalculation, is
/// folded in only after the query has succeeded; when it fails that line is
/// never reached, `has_peer_latency` stays false, and
/// `gst_aggregator_get_latency_unlocked` hands a force-live aggregator a
/// latency of zero. The mixers then run with no slack at all where they were
/// configured for `MIN_UPSTREAM_LATENCY_NS`, and they re-ask on every pass of
/// the aggregate loop for ever: on air on 2026-09-12 that was 950,278
/// "Latency query failed" warnings from the compositor and 691,333 from the
/// audio mixer in a few hours, which is one per output frame each.
///
/// Two pipelines that are each given the same clock and base time do not have
/// a latency to negotiate across the join, so this answers zero and lets the
/// aggregator raise it to the figure it was configured with. `pad` must be the
/// proxy source's **src** pad, which is where an upstream query passes.
pub fn answer_latency_here(element: &gst::Element) -> Result<()> {
    let pad = element
        .static_pad("src")
        .with_context(|| format!("{} has no src pad", element.name()))?;
    pad.add_probe(gst::PadProbeType::QUERY_UPSTREAM, |_pad, info| {
        let Some(query) = info.query_mut() else {
            return gst::PadProbeReturn::Ok;
        };
        let gst::QueryViewMut::Latency(latency) = query.view_mut() else {
            return gst::PadProbeReturn::Ok;
        };
        // Live, because the programme is; no minimum, because the join adds
        // none; no maximum, because nothing here imposes one.
        latency.set(true, gst::ClockTime::ZERO, gst::ClockTime::NONE);
        gst::PadProbeReturn::Handled
    })
    .context("installing the latency answer on a proxy source")?;
    Ok(())
}

/// Let a flush go no further than this queue.
///
/// A source's pipeline sends a flush across its proxies before it goes to
/// NULL, because that is the one event that reaches a thread of its own that
/// is parked pushing into the queue on the far side (`Input::wake_branches`).
/// That queue is all it has to reach. Left to travel it ends at a compositor
/// pad, and a `FLUSH_STOP` there clears the pad's buffer from the sender's
/// thread with no lock held, which frees a frame under the compositor's scaler
/// threads when it lands mid cycle: see [`after_next_frame`]. A restart in
/// place cannot hide the slot first the way the slot pool does, because the
/// slot is on air, and it cannot wait for a quiet moment either, because its
/// flush stop has to follow the restart at once.
///
/// So the flush is dropped at the queue's src pad. The pad's own flushing flag
/// is set and cleared before a probe is asked, and the queue empties itself
/// and restarts its task whatever becomes of the event, so the queue flushes
/// exactly as it did. What is below keeps running, and the compositor keeps
/// the source's last frame up until the first new one, which is the freeze a
/// restart wants.
///
/// What a flush would have thrown away below this queue is still thrown away,
/// without the flush: see [`discard_queued_below`].
pub fn stop_flushes_here(queue: &gst::Element) -> Result<()> {
    let pad = queue
        .static_pad("src")
        .with_context(|| format!("{} has no src pad", queue.name()))?;
    let kinds = gst::PadProbeType::EVENT_FLUSH | gst::PadProbeType::EVENT_DOWNSTREAM;
    pad.add_probe(kinds, |pad, info| match info.event().map(|e| e.type_()) {
        Some(gst::EventType::FlushStart) => gst::PadProbeReturn::Drop,
        Some(gst::EventType::FlushStop) => {
            discard_queued_below(pad);
            gst::PadProbeReturn::Drop
        }
        _ => gst::PadProbeReturn::Ok,
    })
    .with_context(|| format!("stopping flushes at {}", queue.name()))?;
    Ok(())
}

/// How many elements below a stopped flush [`discard_queued_below`] walks
/// before it gives up on a path.
const DISCARD_DEPTH: usize = 12;

/// Throw away, as they leave, the frames already waiting in the first queue
/// on every path below `src`, and nothing after them. Answers how many queues
/// had something to throw away.
///
/// A flush that [`stop_flushes_here`] stops is one that restarts the stream's
/// timeline: a source's flushing seek, or a source restarting in place. The
/// queue it stops at is emptied, but each slot queue below the source's tee
/// still held up to a second of frames timed on the old timeline. The frames
/// of the new one arrived behind them with running times from zero again, so
/// the slot queue read its level as the new frames' time less the old ones',
/// which is nothing, and filled to its byte backstop: 60 frames of 1080p, 186
/// MB, after a seek, while the programme went on showing the old position for
/// the second those frames took to drain. Those are exactly the frames the
/// flush was sent to clear.
///
/// So they are counted at the moment the flush stop goes by, which is when
/// nothing new can have reached them yet (a flush stop takes the stream lock
/// of the pad it passes, so the thread that fed them is out of its push), and
/// that many items are dropped at each queue's src pad as they come out. The
/// queue empties at once and the frame the compositor is holding stays up,
/// which is the same freeze the stopped flush keeps for a restart. Any flush
/// through the queue ends the count, since it empties the queue itself. The
/// walk stops at the first queue on a path and at any aggregator, so it never
/// reaches another source's frames.
pub fn discard_queued_below(src: &gst::Pad) -> usize {
    let aggregator = gst::glib::Type::from_name("GstAggregator");
    let mut armed = 0;
    let mut paths = vec![(src.clone(), 0usize)];
    while let Some((pad, depth)) = paths.pop() {
        let Some(element) = pad.peer().and_then(|p| p.parent_element()) else { continue };
        if aggregator.is_some_and(|t| element.type_().is_a(t)) {
            continue;
        }
        if element.factory().is_some_and(|f| f.name() == "queue") {
            let queued = element.property::<u32>("current-level-buffers");
            if let (true, Some(out)) = (queued > 0, element.static_pad("src")) {
                discard_next(&out, queued);
                debug!(queue = %element.name(), frames = queued, "discarding what a stopped flush left queued");
                armed += 1;
            }
            continue;
        }
        if depth < DISCARD_DEPTH {
            paths.extend(element.src_pads().into_iter().map(|p| (p, depth + 1)));
        }
    }
    armed
}

/// Drop the next `count` buffers leaving `pad`, then let everything through.
fn discard_next(pad: &gst::Pad, count: u32) {
    let left = std::sync::atomic::AtomicU32::new(count);
    let kinds = gst::PadProbeType::BUFFER | gst::PadProbeType::BUFFER_LIST | gst::PadProbeType::EVENT_FLUSH;
    pad.add_probe(kinds, move |_, info| {
        let items = match &info.data {
            Some(gst::PadProbeData::Buffer(_)) => 1,
            Some(gst::PadProbeData::BufferList(list)) => list.len() as u32,
            _ => return gst::PadProbeReturn::Remove,
        };
        let before = left.load(std::sync::atomic::Ordering::Relaxed);
        if before == 0 {
            return gst::PadProbeReturn::Remove;
        }
        left.store(before.saturating_sub(items), std::sync::atomic::Ordering::Relaxed);
        gst::PadProbeReturn::Drop
    });
}

/// Declare a fixed latency budget at this element's src pad.
///
/// The other half of `answer_latency_here`. That one says "the join adds
/// nothing", which is true of a proxy between two pipelines on one machine.
/// A source that arrived over a network has a real figure: the jitter buffer
/// or the SRT latency it was configured with. Declaring it means every sink
/// downstream delays by the same amount, which is what keeps two remote
/// cameras and a local file in lip sync. Without it the receiver's buffering
/// is invisible and the local file runs early by exactly that much.
///
/// 04 section 4: one budget per remote source, answered on LATENCY.
pub fn declare_latency(element: &gst::Element, ms: u32) -> Result<()> {
    let pad = element
        .static_pad("src")
        .with_context(|| format!("{} has no src pad to declare a latency on", element.name()))?;
    let budget = gst::ClockTime::from_mseconds(ms as u64);
    pad.add_probe(gst::PadProbeType::QUERY_UPSTREAM, move |_pad, info| {
        let Some(query) = info.query_mut() else {
            return gst::PadProbeReturn::Ok;
        };
        let gst::QueryViewMut::Latency(latency) = query.view_mut() else {
            return gst::PadProbeReturn::Ok;
        };
        // Live, because a remote camera is; the budget as the minimum, so
        // everything downstream waits for it; no ceiling, because the budget
        // is the answer and not a range to negotiate within.
        latency.set(true, budget, gst::ClockTime::NONE);
        gst::PadProbeReturn::Handled
    })
    .context("installing the latency budget on a remote source")?;
    Ok(())
}

/// Answer this element's downstream negotiation queries at its own src pad
/// instead of letting them travel, and answer the caps one with `caps`.
///
/// For an aggregator inside a source pipeline this is the difference between
/// negotiating in microseconds and stopping dead. `gst_aggregator_default_negotiate`
/// begins with `gst_pad_peer_query_caps (srcpad, template_caps)`, and the
/// template caps of a compositor's src pad are every raw video format there
/// is. From a layered source's compositor that query travels the whole
/// normalising chain, through two converters and a scaler that each expand it
/// again, and then across `proxysink` into the programme pipeline, where it
/// ends on a sink pad of the programme's own compositor. So the source's video
/// negotiation waits on the programme's compositor, which is the one element
/// on the rig that is regularly busy for a long time: adding a pad for a new
/// source, releasing one for a source that has gone.
///
/// Caught in the act on 2026-09-12 on a rig running eight sources with a
/// superimposed page added and removed every round. A source was judged
/// stalled having delivered four frames; its counters said twelve page frames
/// and eighteen decoded video frames had reached its compositor and four had
/// come out, while its audio mixer had produced 224 buffers over the same
/// window. A three second sample of every thread in the process showed exactly
/// one thread inside `gst_aggregator_default_negotiate`, and it was that
/// source's compositor, for 792 of 1803 samples. The five healthy layered
/// compositors were not in it at all. A compositor renegotiates twice in the
/// life of a source, once for each layer, so this was not a loop: it was one
/// caps query that did not come back.
///
/// The chain downstream of these aggregators ends at a capsfilter pinned to
/// the canvas, so there is nothing to negotiate that is not known here
/// already. Answering it here makes the source's video independent of what the
/// programme is doing, which is the property the whole two-pipeline design
/// exists to give and the one place it was not being had.
pub fn answer_negotiation_here(element: &gst::Element, caps: &gst::Caps) -> Result<()> {
    let pad = element
        .static_pad("src")
        .with_context(|| format!("{} has no src pad", element.name()))?;
    let answer = caps.clone();
    pad.add_probe(gst::PadProbeType::QUERY_DOWNSTREAM, move |_pad, info| {
        let Some(query) = info.query_mut() else {
            return gst::PadProbeReturn::Ok;
        };
        match query.view_mut() {
            gst::QueryViewMut::Caps(q) => {
                // Honour the filter the asker sent, as a real peer would: the
                // aggregator passes its own template caps and expects an
                // answer inside them.
                let result = match q.filter() {
                    Some(filter) => {
                        filter.intersect_with_mode(&answer, gst::CapsIntersectMode::First)
                    }
                    None => answer.clone(),
                };
                q.set_result(&result);
                gst::PadProbeReturn::Handled
            }
            // Every successful caps negotiation is followed by
            // `gst_aggregator_do_allocation`, which sends an allocation query
            // down the same road and so across the same proxy. Answered here
            // with nothing on offer, which is what the aggregator already
            // copes with: the query failing outright is "not a problem, just
            // debug a little" in its own words, and this is the same outcome
            // without the wait. Nothing downstream of these aggregators offers
            // a pool worth having anyway; the next element is a plain
            // videoconvert in system memory.
            //
            // Measured over three identical twenty minute runs of the same
            // rig, twenty nine rounds each, counting the times the supervisor
            // judged a source stalled and the times it rebuilt one: 108 and 86
            // with both queries crossing, 64 and 42 with the caps query
            // answered here, 54 and 30 with this one answered too.
            gst::QueryViewMut::Allocation(_) => gst::PadProbeReturn::Handled,
            _ => gst::PadProbeReturn::Ok,
        }
    })
    .context("installing the negotiation answer on an aggregator")?;
    Ok(())
}

/// Rewrites the CAPS event passing through `pad` so that every colorimetry
/// field is known.
///
/// Hardware decoders on macOS hand out things like `0:4:0:0`: a matrix but no
/// range. GStreamer's converters treat an unknown range as full range, so a
/// stream that is in fact 16..235 (every H.264 stream without a VUI is, by
/// convention) gets its blacks and whites compressed when it is converted to
/// the canvas, or, worse, sets the compositor's output to "unknown" and
/// stretches the correctly tagged sources next to it. When the range is
/// missing the whole tag is treated as a guess and replaced by the default
/// for the picture size (BT.601 for SD, BT.709 for HD, both limited range);
/// when only the other fields are missing they are filled from that default.
pub fn assume_broadcast_colorimetry(element: &gst::Element, pad: &str) -> Result<()> {
    let pad = element
        .static_pad(pad)
        .with_context(|| format!("{} has no {pad} pad", element.name()))?;
    pad.add_probe(gst::PadProbeType::EVENT_DOWNSTREAM, |_pad, info| {
        let Some(gst::PadProbeData::Event(ev)) = &info.data else {
            return gst::PadProbeReturn::Ok;
        };
        let gst::EventView::Caps(c) = ev.view() else {
            return gst::PadProbeReturn::Ok;
        };
        if let Some(caps) = completed_colorimetry(c.caps()) {
            info.data = Some(gst::PadProbeData::Event(gst::event::Caps::new(&caps)));
        }
        gst::PadProbeReturn::Ok
    })
    .context("installing colorimetry probe")?;
    Ok(())
}

/// The caps with their colorimetry completed as described above, or `None`
/// when they are not raw video or already fully tagged.
pub fn completed_colorimetry(caps: &gst::CapsRef) -> Option<gst::Caps> {
    use gstreamer_video::{
        VideoColorMatrix, VideoColorPrimaries, VideoColorRange, VideoColorimetry, VideoInfo,
        VideoTransferFunction,
    };
    let s = caps.structure(0)?;
    if s.name() != "video/x-raw" || !s.has_field("colorimetry") {
        return None;
    }
    let info = VideoInfo::from_caps(caps).ok()?;
    let have = info.colorimetry();
    let default = VideoInfo::builder(info.format(), info.width(), info.height())
        .build()
        .ok()?
        .colorimetry();
    let want = if have.range() == VideoColorRange::Unknown {
        default
    } else {
        VideoColorimetry::new(
            have.range(),
            if have.matrix() == VideoColorMatrix::Unknown { default.matrix() } else { have.matrix() },
            if have.transfer() == VideoTransferFunction::Unknown {
                default.transfer()
            } else {
                have.transfer()
            },
            if have.primaries() == VideoColorPrimaries::Unknown {
                default.primaries()
            } else {
                have.primaries()
            },
        )
    };
    if want == have {
        return None;
    }
    let mut caps = caps.copy();
    caps.get_mut()?.set("colorimetry", want.to_string());
    Some(caps)
}

/// Who a bus message belongs to.
///
/// The mixer used to work this out by stripping an `input-` or `output-`
/// prefix off a label it had made itself, which meant the attribution of every
/// error depended on a naming convention nothing enforced. The owner is
/// declared when the watcher is installed, so a message can only be attributed
/// to the thing that actually posted it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusOwner {
    /// The programme pipeline, the one failure this design cannot absorb.
    Programme,
    Source(String),
    Output(String),
    Multiview,
    /// Anything else with a bus, named for the log.
    Other(String),
}

impl std::fmt::Display for BusOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label())
    }
}

impl BusOwner {
    /// What this owner is called in a log line and a thread name.
    pub fn label(&self) -> String {
        match self {
            Self::Programme => "program".into(),
            Self::Source(id) => format!("input-{id}"),
            Self::Output(id) => format!("output-{id}"),
            Self::Multiview => "multiview".into(),
            Self::Other(name) => name.clone(),
        }
    }

    pub fn source(&self) -> Option<&str> {
        match self {
            Self::Source(id) => Some(id),
            _ => None,
        }
    }

    pub fn output(&self) -> Option<&str> {
        match self {
            Self::Output(id) => Some(id),
            _ => None,
        }
    }
}

/// Messages we care about from a pipeline bus.
#[derive(Debug, Clone)]
pub enum BusEvent {
    Error { pipeline: BusOwner, src: String, message: String, debug: Option<String> },
    Warning { pipeline: BusOwner, src: String, message: String },
    Eos { pipeline: BusOwner },
    /// Peak level per channel in dBFS, from a `level` element. `src` is that
    /// element's name, which is the only thing in the message that says which
    /// meter it came from: the program's own and one per source all post on the
    /// same bus, and without the name they are indistinguishable.
    Level { src: String, peak_db: Vec<f64> },
}

/// A running bus watcher. Dropping it stops the thread and guarantees no
/// further messages are delivered from that pipeline.
///
/// This matters more than it looks. A retired output pipeline whose watcher
/// kept running would deliver its dying error *after* the replacement was
/// already up, and the mixer would read that as a fresh failure and reconnect
/// again. Each reconnect leaves another orphaned watcher, so the mistake
/// sustains itself: a permanent low-grade reconnect loop that never resolves.
pub struct BusWatch {
    stop: Arc<AtomicBool>,
}

impl Drop for BusWatch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// Device handles that every pipeline in this process shares rather than each
/// making one of its own.
///
/// An element that needs one asks for it on the bus and, hearing nothing back,
/// makes its own. On this Mac the VideoToolbox decoder made a fresh
/// `GstGLDisplay` for every input pipeline and none of them were ever freed:
/// over 34 add and remove cycles of a superimposed web source there were 31
/// `gldisplay-event` threads still running and four descriptors a cycle that
/// never came back, which is the shape of the descriptor leak seen on air.
/// Answering with the first display created is what GStreamer's own
/// documentation tells an application hosting several pipelines to do.
///
/// Only the GL display, which is documented as shareable and is the one
/// measured here. Anything else a pipeline asks for is left to it.
const SHARED_CONTEXT_TYPES: &[&str] = &["gst.gl.GLDisplay", "gst.gl.app_context"];

fn shared_contexts() -> &'static Mutex<std::collections::HashMap<String, gst::Context>> {
    static CONTEXTS: std::sync::OnceLock<Mutex<std::collections::HashMap<String, gst::Context>>> =
        std::sync::OnceLock::new();
    CONTEXTS.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// Answer a pipeline's requests for a shared device handle, and remember the
/// ones it makes for itself.
///
/// A synchronous handler, because it has to be. A `need-context` message is
/// posted from the element's own thread and answered before that call returns;
/// by the time an asynchronous watcher popped it off the queue the element
/// would have given up waiting and made its own. Everything is passed on to
/// the queue afterwards, so the ordinary watcher below sees what it always saw.
fn share_device_contexts(bus: &gst::Bus) {
    bus.set_sync_handler(|_bus, msg| {
        match msg.view() {
            gst::MessageView::NeedContext(need) => {
                let wanted = need.context_type();
                if SHARED_CONTEXT_TYPES.contains(&wanted) {
                    let held = shared_contexts().lock().ok().and_then(|c| c.get(wanted).cloned());
                    if let (Some(ctx), Some(el)) = (
                        held,
                        msg.src().and_then(|s| s.downcast_ref::<gst::Element>()),
                    ) {
                        el.set_context(&ctx);
                    }
                }
            }
            gst::MessageView::HaveContext(have) => {
                let ctx = have.context();
                let kind = ctx.context_type().to_string();
                if SHARED_CONTEXT_TYPES.contains(&kind.as_str()) {
                    if let Ok(mut held) = shared_contexts().lock() {
                        held.entry(kind).or_insert(ctx);
                    }
                }
            }
            _ => {}
        }
        gst::BusSyncReply::Pass
    });
}

/// Watch a pipeline bus on a dedicated thread and forward the interesting
/// messages, until the returned `BusWatch` is dropped.
///
/// Polling rather than `add_watch` deliberately: `add_watch` needs a GLib main
/// loop running on some thread, and introducing one alongside a Tokio runtime
/// buys nothing here.
#[must_use = "dropping the BusWatch immediately stops the watcher"]
pub fn watch_bus(
    pipeline: &gst::Pipeline,
    owner: BusOwner,
    tx: tokio::sync::mpsc::Sender<BusEvent>,
) -> Result<BusWatch> {
    let label = owner.label();
    let bus = pipeline.bus().context("pipeline has no bus")?;
    share_device_contexts(&bus);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    std::thread::Builder::new()
        .name(format!("bus-{label}"))
        .spawn(move || loop {
            if flag.load(Ordering::SeqCst) || tx.is_closed() {
                return;
            }
            let Some(msg) = bus.timed_pop(gst::ClockTime::from_mseconds(200)) else {
                continue;
            };
            use gst::MessageView;
            let event = match msg.view() {
                MessageView::Error(e) => {
                    let src = e
                        .src()
                        .map(|s| s.path_string().to_string())
                        .unwrap_or_else(|| "unknown".into());
                    error!(pipeline = %label, %src, error = %e.error(), "pipeline error");
                    Some(BusEvent::Error {
                        pipeline: owner.clone(),
                        src,
                        message: e.error().to_string(),
                        debug: e.debug().map(|d| d.to_string()),
                    })
                }
                MessageView::Warning(w) => {
                    let src = w
                        .src()
                        .map(|s| s.path_string().to_string())
                        .unwrap_or_else(|| "unknown".into());
                    warn!(pipeline = %label, %src, warning = %w.error(), detail = ?w.debug(), "pipeline warning");
                    Some(BusEvent::Warning {
                        pipeline: owner.clone(),
                        src,
                        message: w.error().to_string(),
                    })
                }
                MessageView::Eos(_) => Some(BusEvent::Eos { pipeline: owner.clone() }),
                MessageView::Element(e) => e
                    .structure()
                    .filter(|s| s.name() == "level")
                    // The telemetry probes read the RMS out of the same
                    // message, and only while a client has asked for them.
                    .inspect(|s| {
                        crate::telemetry::note_level(
                            e.src().map(|o| o.name().to_string()).as_deref(),
                            s,
                        )
                    })
                    .and_then(parse_level)
                    .map(|peak_db| BusEvent::Level {
                        // The element's own name, not its path. A path carries
                        // the pipeline in front of it, and the names these are
                        // matched against are the ones the elements were built
                        // with. A message with no source object at all cannot
                        // be attributed to anything, and "unknown" matches no
                        // meter, so it is dropped downstream rather than here.
                        src: e
                            .src()
                            .map(|s| s.name().to_string())
                            .unwrap_or_else(|| "unknown".into()),
                        peak_db,
                    }),
                _ => None,
            };
            if let Some(ev) = event {
                // Re-check immediately before sending. Without this a message
                // already in hand when the watcher was stopped would still be
                // delivered, and a stale error is exactly what we are guarding
                // against.
                if flag.load(Ordering::SeqCst) {
                    return;
                }
                if !deliver(&tx, ev, &label) {
                    return;
                }
            }
        })
        .context("spawning bus watcher thread")?;
    Ok(BusWatch { stop })
}

/// Put one bus message on the queue. False means the watcher should stop.
///
/// The queue is bounded, so a full one has to mean something. A meter reading
/// is dropped: they arrive ten a second per source, the next one is along in
/// 100 ms, and a mixer too busy to read them has nothing to gain from a
/// backlog of stale peaks. Everything else (an error, a warning, an end of
/// stream) is a thing that happened once and decides whether a source is
/// rebuilt, so this thread waits for room. Waiting here is safe: it is a
/// watcher thread of ours polling the bus, not a GStreamer streaming thread,
/// and nothing upstream of it is carrying the programme.
fn deliver(tx: &tokio::sync::mpsc::Sender<BusEvent>, ev: BusEvent, label: &str) -> bool {
    match tx.try_send(ev) {
        Ok(()) => true,
        Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => false,
        Err(tokio::sync::mpsc::error::TrySendError::Full(BusEvent::Level { src, .. })) => {
            tracing::debug!(pipeline = %label, %src, "dropped a meter reading: the mixer queue is full");
            true
        }
        Err(tokio::sync::mpsc::error::TrySendError::Full(other)) => {
            warn!(pipeline = %label, "the mixer queue is full; waiting to report a bus message");
            tx.blocking_send(other).is_ok()
        }
    }
}

/// Pull the per-channel peak out of a `level` element message.
///
/// The field is a GValueArray of doubles. Read it defensively: this is a
/// cosmetic meter, and a plugin that shapes the message differently must not
/// be able to take the bus watcher down with it.
fn parse_level(s: &gst::StructureRef) -> Option<Vec<f64>> {
    let array = s.get::<glib::ValueArray>("peak").ok()?;
    Some(array.iter().filter_map(|v| v.get::<f64>().ok()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init() {
        let _ = gst::init();
    }

    /// 0.3.33 crash looped on Ubuntu 22.04: GStreamer 1.20 has no
    /// `force-live`, and the builder panicked on the unknown property before
    /// the fallback could run. `queue` has never had it, so this is the 1.20
    /// case on any GStreamer.
    #[test]
    fn an_element_without_force_live_is_built_plain_instead_of_panicking() {
        init();
        assert!(!factory_has_property("queue", "force-live"));
        let el = make_live_aggregator("queue", "no-force-live").expect("built without the property");
        assert!(!is_force_live(&el));
        assert!(!factory_has_property("no-such-element", "force-live"));

        let (major, minor, ..) = gst::version();
        let expected = (major, minor) >= (1, 22);
        assert_eq!(factory_has_property("compositor", "force-live"), expected);
        let comp = make_live_aggregator("compositor", "maybe-force-live").unwrap();
        assert_eq!(is_force_live(&comp), expected, "force-live is used wherever it exists");
    }

    /// The 1.20 fallback keeps output timing: a compositor built without
    /// `force-live`, with nothing in front of it but the live backdrop, still
    /// produces frames on schedule from the clock.
    #[test]
    fn a_plain_compositor_with_a_backdrop_keeps_time() {
        init();
        let pipeline = gst::Pipeline::with_name("plain-comp");
        let comp = build_aggregator("compositor", "pc-comp", false).unwrap();
        assert!(!is_force_live(&comp));
        let caps = capsfilter(
            "pc-caps",
            &crate::caps::CanvasCaps::video_at(64, 36, gst::Fraction::new(30, 1)),
        )
        .unwrap();
        let sink = gstreamer_app::AppSink::builder().name("pc-sink").sync(true).build();
        let sink_el: gst::Element = sink.clone().upcast();
        pipeline.add_many([&comp, &caps, &sink_el]).unwrap();
        gst::Element::link_many([&comp, &caps, &sink_el]).unwrap();
        live_backdrop(pipeline.upcast_ref(), &comp, "pc-bg", gst::Fraction::new(30, 1)).unwrap();

        pipeline.set_state(gst::State::Playing).unwrap();
        let mut pts = Vec::new();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while pts.len() < 30 && std::time::Instant::now() < deadline {
            if let Some(sample) = sink.try_pull_sample(gst::ClockTime::from_mseconds(500)) {
                if let Some(p) = sample.buffer().and_then(|b| b.pts()) {
                    pts.push(p);
                }
            }
        }
        pipeline.set_state(gst::State::Null).unwrap();
        assert_eq!(pts.len(), 30, "a second of frames from a compositor with only the backdrop");
        for pair in pts.windows(2) {
            let step = pair[1].saturating_sub(pair[0]);
            assert!(
                step.mseconds().abs_diff(33) <= 1,
                "frames one thirtieth of a second apart, got {step}"
            );
        }
    }

    /// A proxy source whose other pipeline is not there cannot answer a
    /// latency query, and one unanswerable source pad fails the query for the
    /// whole programme (`gst_pad_query_latency_default`). That is the state
    /// every source is in while it is being built, torn down, or held with its
    /// last frame on air. The answer has to come from this side.
    #[test]
    fn a_latency_query_is_answered_without_the_other_pipeline() {
        init();
        let pipeline = gst::Pipeline::with_name("latency-answer");
        let proxy = make("proxysrc", "la-proxy").unwrap();
        let sink = make("fakesink", "la-sink").unwrap();
        pipeline.add_many([&proxy, &sink]).unwrap();
        proxy.link(&sink).unwrap();
        let src = proxy.static_pad("src").unwrap();

        // As it stands, with nothing on the other side of the proxy.
        let mut query = gst::query::Latency::new();
        let before = src.query(&mut query);

        answer_latency_here(&proxy).unwrap();
        let mut query = gst::query::Latency::new();
        assert!(src.query(&mut query), "the answer should stand in for the other pipeline");
        let (live, min, max) = query.result();
        assert!(live, "the programme is live");
        assert_eq!(min, gst::ClockTime::ZERO, "the join itself adds nothing");
        assert!(max.is_none(), "and imposes no ceiling");
        // Not asserted the other way round: an unconfigured proxysrc answering
        // at all is a detail of that element, and the point of this is that it
        // no longer matters either way.
        let _ = before;
    }

    /// The caps answer has to actually short-circuit the query, or the fix is
    /// a comment. Downstream here says I420 and the answer says AYUV: if the
    /// query still travelled, the answer would be I420.
    #[test]
    fn an_answered_negotiation_query_never_reaches_downstream() {
        init();
        let pipeline = gst::Pipeline::with_name("caps-answer");
        let comp = make_live_aggregator("compositor", "ca-comp").unwrap();
        let downstream = capsfilter(
            "ca-filter",
            &gst::Caps::builder("video/x-raw").field("format", "I420").build(),
        )
        .unwrap();
        let sink = make("fakesink", "ca-sink").unwrap();
        pipeline.add_many([&comp, &downstream, &sink]).unwrap();
        gst::Element::link_many([&comp, &downstream, &sink]).unwrap();

        let answer = gst::Caps::builder("video/x-raw")
            .field("format", "AYUV")
            .field("width", 1280i32)
            .field("height", 720i32)
            .build();
        answer_negotiation_here(&comp, &answer).unwrap();

        let src = comp.static_pad("src").unwrap();
        let got = src.peer_query_caps(None);
        assert_eq!(got, answer, "the query should have been answered here");

        // And a filter is honoured, the way a real peer would honour it: the
        // aggregator sends its whole template and expects an answer inside it.
        let filter = gst::Caps::builder("video/x-raw").field("width", 1280i32).build();
        let got = src.peer_query_caps(Some(&filter));
        assert!(got.is_subset(&filter), "answer {got} is outside the filter {filter}");
        assert!(!got.is_empty(), "the filter and the answer do intersect");

        // And the allocation query that follows every negotiation is answered
        // here too, with nothing on offer.
        let mut alloc = gst::query::Allocation::new(Some(&answer), true);
        assert!(src.peer_query(&mut alloc), "the allocation query should be answered here");
        assert_eq!(alloc.allocation_pools().count(), 0, "nothing was offered, and that is the answer");
    }

    #[test]
    fn dropping_a_bus_watch_stops_delivery() {
        init();
        let pipeline = gst::Pipeline::with_name("watched");
        let (tx, mut rx) = tokio::sync::mpsc::channel(16);
        let watch = watch_bus(&pipeline, BusOwner::Other("watched".into()), tx).unwrap();

        let bus = pipeline.bus().unwrap();
        bus.post(gst::message::Eos::new()).unwrap();
        std::thread::sleep(Duration::from_millis(400));
        assert!(matches!(rx.try_recv(), Ok(BusEvent::Eos { .. })), "live watcher should deliver");

        drop(watch);
        std::thread::sleep(Duration::from_millis(400));
        // Anything posted after the watch is gone must never arrive, or a
        // retired pipeline's dying error would trigger a spurious reconnect.
        bus.post(gst::message::Eos::new()).unwrap();
        std::thread::sleep(Duration::from_millis(400));
        assert!(rx.try_recv().is_err(), "stopped watcher still delivered a message");

        let _ = pipeline.set_state(gst::State::Null);
    }

    #[test]
    fn queue_time_is_configured_in_nanoseconds() {
        init();
        let q = queue_time("q", 5.0, true).unwrap();
        assert_eq!(q.property::<u64>("max-size-time"), 5_000_000_000);
        assert_eq!(q.property::<u32>("max-size-buffers"), backstop::buffers_for(5.0));
        assert_eq!(queue_level_secs(&q), 0.0);
    }

    #[test]
    fn a_blocked_preview_keeps_only_two_pending_frames() {
        init();
        let pipeline = gst::Pipeline::new();
        let source = gstreamer_app::AppSrc::builder().format(gst::Format::Time).build();
        let queue = queue_preview("bounded-preview").unwrap();
        let sink = make("fakesink", "slow-preview").unwrap();
        sink.set_property("async", false);
        let (release, wait) = std::sync::mpsc::channel();
        let wait = std::sync::Mutex::new(wait);
        sink.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |_, _| {
            let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(30));
            gst::PadProbeReturn::Remove
        });
        pipeline.add_many([source.upcast_ref(), &queue, &sink]).unwrap();
        gst::Element::link_many([source.upcast_ref(), &queue, &sink]).unwrap();
        pipeline.set_state(gst::State::Playing).unwrap();
        for n in 0..100 {
            let mut buffer = gst::Buffer::with_size(1024).unwrap();
            buffer.get_mut().unwrap().set_pts(gst::ClockTime::from_mseconds(n));
            source.push_buffer(buffer).unwrap();
        }
        // Until the source is empty and the queue has settled. The source
        // reads empty as soon as its thread takes the last buffer, a moment
        // before that buffer reaches the queue, and runners measured one
        // there. The sink is held for thirty seconds, not three, so a slow
        // runner cannot let it go before the queue is read.
        let until = std::time::Instant::now() + Duration::from_secs(10);
        let settled = || source.current_level_bytes() == 0 && queue.property::<u32>("current-level-buffers") >= 2;
        while !settled() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(50));
        let queued = queue.property::<u32>("current-level-buffers");
        release.send(()).unwrap();
        pipeline.set_state(gst::State::Null).unwrap();
        // At most two is the promise. It reads two alone; with the rest of
        // the suite on the machine, Linux and macOS runners read one, fifty
        // runs out of fifty alone did not, and one is no backlog either.
        assert!((1..=2).contains(&queued), "a slow preview retained a backlog of full canvas frames: {queued}");
    }

    /// The flush a restarting source sends across its proxy has to flush the
    /// queue it lands in and go no further, and the queue has to carry
    /// buffers again after it. If the first half fails a `FLUSH_STOP` reaches
    /// a compositor pad again; if the second fails a restarted source stays
    /// black.
    #[test]
    fn a_flush_stops_at_the_queue_and_the_queue_carries_on() {
        init();
        let pipeline = gst::Pipeline::new();
        let source = gstreamer_app::AppSrc::builder().format(gst::Format::Time).build();
        let queue = queue_thread("flush-boundary").unwrap();
        stop_flushes_here(&queue).unwrap();
        let sink = make("fakesink", "below-the-boundary").unwrap();
        sink.set_property("async", false);
        sink.set_property("sync", false);
        let flushes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let buffers = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (saw_flush, saw_buffer) = (flushes.clone(), buffers.clone());
        let kinds = gst::PadProbeType::EVENT_FLUSH | gst::PadProbeType::EVENT_DOWNSTREAM | gst::PadProbeType::BUFFER;
        sink.static_pad("sink").unwrap().add_probe(kinds, move |_, info| {
            match info.event().map(|e| e.type_()) {
                Some(gst::EventType::FlushStart | gst::EventType::FlushStop) => {
                    saw_flush.fetch_add(1, Ordering::SeqCst);
                }
                None => {
                    saw_buffer.fetch_add(1, Ordering::SeqCst);
                }
                _ => {}
            }
            gst::PadProbeReturn::Ok
        });
        pipeline.add_many([source.upcast_ref(), &queue, &sink]).unwrap();
        gst::Element::link_many([source.upcast_ref(), &queue, &sink]).unwrap();
        pipeline.set_state(gst::State::Playing).unwrap();
        let push = |n: u64| {
            let mut buffer = gst::Buffer::with_size(16).unwrap();
            buffer.get_mut().unwrap().set_pts(gst::ClockTime::from_mseconds(n));
            let _ = source.push_buffer(buffer);
        };
        let settle = |want: usize| {
            let until = std::time::Instant::now() + Duration::from_secs(2);
            while buffers.load(Ordering::SeqCst) < want && std::time::Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        push(0);
        settle(1);
        let entry = queue.static_pad("sink").unwrap();
        wake_chain(&entry);
        let flushing = queue.static_pad("src").unwrap().pad_flags().contains(gst::PadFlags::FLUSHING);
        resume_chain(&entry);
        let before = buffers.load(Ordering::SeqCst);
        push(40);
        settle(before + 1);
        let after = buffers.load(Ordering::SeqCst);
        pipeline.set_state(gst::State::Null).unwrap();
        assert!(flushing, "the queue's own src pad did not go flushing, so the queue was not flushed");
        assert_eq!(flushes.load(Ordering::SeqCst), 0, "a flush event got below the queue");
        assert!(after > before, "nothing came through the queue after the flush was ended");
    }

    /// A flush stopped at a source's branch queue still clears what was queued
    /// below it, as a slot queue is: a source's tee, a slot's valve and its
    /// queue, with the compositor stood in for by a sink that holds its first
    /// frame. Before 0.3.38 the frames of the old timeline stayed in the slot
    /// queue and every one of them was drawn after the seek that flushed them.
    #[test]
    fn a_stopped_flush_still_clears_the_slot_queues_below_it() {
        init();
        let pipeline = gst::Pipeline::new();
        let source = gstreamer_app::AppSrc::builder().format(gst::Format::Time).build();
        let head = queue_thread("branch-q").unwrap();
        stop_flushes_here(&head).unwrap();
        let tee = make("tee", "branch-tee").unwrap();
        let gate = make("valve", "slot-gate").unwrap();
        let slot = queue_thread("slot-q").unwrap();
        let sink = make("fakesink", "compositor-pad").unwrap();
        sink.set_property("async", false);
        sink.set_property("sync", false);
        let chain = [source.upcast_ref(), &head, &tee, &gate, &slot, &sink];
        pipeline.add_many(chain).unwrap();
        gst::Element::link_many(chain).unwrap();

        // The sink holds the first frame until it is let go, so the slot
        // queue fills behind it the way a compositor pad makes it fill.
        let held = Arc::new((std::sync::Mutex::new(true), std::sync::Condvar::new()));
        let flushed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (old, new) = (Arc::new(std::sync::atomic::AtomicUsize::new(0)), Arc::new(std::sync::atomic::AtomicUsize::new(0)));
        let (h, f, o, n) = (held.clone(), flushed.clone(), old.clone(), new.clone());
        sink.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |_, info| {
            let offset = info.buffer().map(|b| b.offset()).unwrap_or(0);
            if f.load(Ordering::SeqCst) {
                if offset < 100 { &o } else { &n }.fetch_add(1, Ordering::SeqCst);
            }
            let (lock, wake) = &*h;
            let mut hold = lock.lock().unwrap();
            while *hold {
                hold = wake.wait(hold).unwrap();
            }
            gst::PadProbeReturn::Ok
        });
        pipeline.set_state(gst::State::Playing).unwrap();
        let push = |n: u64| {
            let mut buffer = gst::Buffer::with_size(16).unwrap();
            let b = buffer.get_mut().unwrap();
            b.set_pts(gst::ClockTime::from_mseconds((n % 100) * 40));
            b.set_offset(n);
            let _ = source.push_buffer(buffer);
        };
        for n in 0..10 {
            push(n);
        }
        let until = std::time::Instant::now() + Duration::from_secs(2);
        while slot.property::<u32>("current-level-buffers") < 9 && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        let queued = slot.property::<u32>("current-level-buffers");

        // The seek: a flush into the branch queue, then a timeline from zero.
        let entry = head.static_pad("sink").unwrap();
        wake_chain(&entry);
        resume_chain(&entry);
        flushed.store(true, Ordering::SeqCst);
        entry.send_event(gst::event::Segment::new(&gst::FormattedSegment::<gst::ClockTime>::new()));
        for n in 100..105 {
            push(n);
        }
        let (lock, wake) = &*held;
        *lock.lock().unwrap() = false;
        wake.notify_all();
        let until = std::time::Instant::now() + Duration::from_secs(2);
        while new.load(Ordering::SeqCst) < 5 && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        pipeline.set_state(gst::State::Null).unwrap();
        assert_eq!(queued, 9, "the slot queue never filled behind the held frame, so this proves nothing");
        assert_eq!(old.load(Ordering::SeqCst), 0, "frames of the old timeline came out of the slot queue after the flush");
        assert_eq!(new.load(Ordering::SeqCst), 5, "the frames of the new timeline did not all come through");
    }

    #[test]
    fn blocking_an_idle_pad_runs_the_work_inline() {
        init();
        let q = queue_time("q", 1.0, false).unwrap();
        let pad = q.static_pad("src").unwrap();
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let f = flag.clone();
        // An idle pad fires the probe on the calling thread and returns no
        // probe id. That is the success path, not an error.
        with_pad_blocked(&pad, Duration::from_secs(2), move || {
            f.store(true, std::sync::atomic::Ordering::SeqCst);
        })
        .expect("blocking an idle pad must succeed");
        assert!(flag.load(std::sync::atomic::Ordering::SeqCst), "work did not run");
    }

    #[test]
    fn blocking_is_repeatable_on_the_same_pad() {
        init();
        // An output that reconnects many times blocks the same pad each time,
        // so the probe must not leave anything behind.
        let q = queue_time("q", 1.0, false).unwrap();
        let pad = q.static_pad("src").unwrap();
        let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        for _ in 0..5 {
            let c = count.clone();
            with_pad_blocked(&pad, Duration::from_secs(2), move || {
                c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            })
            .unwrap();
        }
        assert_eq!(count.load(std::sync::atomic::Ordering::SeqCst), 5);
    }

    /// A pad that never goes idle used to leave the probe installed, so the
    /// closure ran whenever the pipeline happened to quieten down: minutes
    /// later, long after the caller had been told the change failed. The work
    /// is cancelled and the probe taken off, and a pad that goes idle
    /// afterwards changes nothing.
    #[test]
    fn a_timed_out_block_cancels_the_work_instead_of_running_it_later() {
        init();
        use std::sync::atomic::AtomicBool;
        // A real pipeline whose sink is stuck inside a push. A src pad in the
        // middle of `gst_pad_push` never reaches an idle point, which is the
        // shape of a busy programme without having to build one.
        let pipeline = gst::Pipeline::with_name("busy");
        let src = make("videotestsrc", "busy-src").unwrap();
        src.set_property("is-live", false);
        let q = queue_time("q", 1.0, false).unwrap();
        let sink = make("fakesink", "busy-sink").unwrap();
        sink.set_property("sync", false);
        pipeline.add_many([&src, &q, &sink]).unwrap();
        gst::Element::link_many([&src, &q, &sink]).unwrap();

        let stuck = std::sync::Arc::new(AtomicBool::new(false));
        let release = std::sync::Arc::new(AtomicBool::new(false));
        let (s, r) = (stuck.clone(), release.clone());
        sink.static_pad("sink")
            .unwrap()
            .add_probe(gst::PadProbeType::BUFFER, move |_p, _i| {
                s.store(true, std::sync::atomic::Ordering::SeqCst);
                while !r.load(std::sync::atomic::Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                gst::PadProbeReturn::Ok
            })
            .unwrap();
        pipeline.set_state(gst::State::Playing).unwrap();
        for _ in 0..200 {
            if stuck.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(stuck.load(std::sync::atomic::Ordering::SeqCst), "the sink never took a buffer");

        let pad = q.static_pad("src").unwrap();
        let ran = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let r = ran.clone();
        let err = with_pad_blocked(&pad, Duration::from_millis(200), move || {
            r.store(true, std::sync::atomic::Ordering::SeqCst);
        })
        .expect_err("a pad that never goes idle must not report success");
        let timeout = err
            .downcast_ref::<BlockTimeout>()
            .copied()
            .expect("the failure says which kind of timeout it was");
        assert_eq!(timeout, BlockTimeout::Cancelled, "nothing ran, so nothing changed");
        assert!(!ran.load(std::sync::atomic::Ordering::SeqCst));

        // Let the pipeline run again. A cancelled closure must stay cancelled,
        // however idle the pad becomes afterwards.
        release.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !ran.load(std::sync::atomic::Ordering::SeqCst),
            "the abandoned closure ran after the caller gave up"
        );

        // And the pad is clean: the next caller still gets its work done.
        let after = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let a = after.clone();
        with_pad_blocked(&pad, Duration::from_secs(5), move || {
            a.store(true, std::sync::atomic::Ordering::SeqCst);
        })
        .expect("the pad should still be usable after a cancelled block");
        assert!(after.load(std::sync::atomic::Ordering::SeqCst));
        let _ = pipeline.set_state(gst::State::Null);
    }

    #[test]
    fn the_two_timeouts_say_different_things() {
        assert_ne!(
            BlockTimeout::Cancelled.to_string(),
            BlockTimeout::AlreadyRunning.to_string()
        );
        assert!(BlockTimeout::Cancelled.to_string().contains("nothing in the pipeline was touched"));
    }

    fn video_caps(colorimetry: Option<&str>, height: i32) -> gst::Caps {
        let mut b = gst::Caps::builder("video/x-raw")
            .field("format", "I420")
            .field("width", height * 16 / 9)
            .field("height", height)
            .field("framerate", gst::Fraction::new(30, 1));
        if let Some(c) = colorimetry {
            b = b.field("colorimetry", c);
        }
        b.build()
    }

    fn colorimetry_of(caps: &gst::Caps) -> String {
        caps.structure(0).unwrap().get::<String>("colorimetry").unwrap()
    }

    #[test]
    fn unknown_range_becomes_limited_range_default_for_the_size() {
        gst::init().unwrap();
        // What vtdec_hw produced for a 720p H.264 stream without a VUI.
        let hd = completed_colorimetry(&video_caps(Some("0:4:0:0"), 720)).unwrap();
        assert_eq!(colorimetry_of(&hd), "bt709");
        let sd = completed_colorimetry(&video_caps(Some("0:4:0:0"), 576)).unwrap();
        assert_eq!(colorimetry_of(&sd), "bt601");
    }

    #[test]
    fn known_range_keeps_its_fields_and_fills_the_rest() {
        gst::init().unwrap();
        // Limited range, BT.601 matrix, nothing else said: keep the matrix.
        let c = completed_colorimetry(&video_caps(Some("1:4:0:0"), 720)).unwrap();
        assert!(colorimetry_of(&c).starts_with("1:4:"), "{}", colorimetry_of(&c));
        assert!(!colorimetry_of(&c).contains(":0"), "{}", colorimetry_of(&c));
    }

    #[test]
    fn complete_or_absent_tags_are_left_alone() {
        gst::init().unwrap();
        assert!(completed_colorimetry(&video_caps(Some("bt709"), 720)).is_none());
        assert!(completed_colorimetry(&video_caps(Some("bt601"), 480)).is_none());
        assert!(completed_colorimetry(&video_caps(None, 720)).is_none());
        let audio = gst::Caps::builder("audio/x-raw").field("colorimetry", "0:0:0:0").build();
        assert!(completed_colorimetry(&audio).is_none());
    }
}
