//! Every status, event and plain data type the control surface carries.
//!
//! These moved out of `state.rs` so that one module is the single source of
//! truth for the wire format. `state.rs` re-exports all of them, so existing
//! `crate::state::MixerStatus` paths keep working; new code should say
//! `crate::MixerStatus`.
//!
//! Every type derives `JsonSchema` as well as `Serialize` and `Deserialize`,
//! which is what lets `core.api` and `protocol.json` be generated rather than
//! written by hand and left to drift.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub type SourceId = String;
pub type OutputId = String;

/// Per kind data a plugin hangs off a status record.
///
/// Flattened into the object, so a plugin's `codec` or `device` key sits
/// beside `id` and `state` rather than under a wrapper. Absent from the JSON
/// when empty, which is every source the core builds itself today.
pub type Extra = Map<String, Value>;

fn extra_is_empty(extra: &Extra) -> bool {
    extra.is_empty()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SourceState {
    /// Pipeline is up but no media has arrived yet.
    Connecting,
    /// Buffers arriving within the stall timeout.
    Live,
    /// Was live, then went quiet. Its program pad is held at alpha 0 so the
    /// slate shows through rather than a frozen frame.
    Stalled,
    /// The input pipeline errored. A retry is scheduled.
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum OutputState {
    Connecting,
    Live,
    Reconnecting,
    Failed,
    /// A person stopped it with `output.stop`. Nothing is sent, and the
    /// address and key are kept for `output.start`.
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SourceStatus {
    pub id: SourceId,
    pub name: String,
    pub uri: String,
    pub state: SourceState,
    pub has_video: bool,
    pub has_audio: bool,
    /// Index into the multiview grid, or None while the source has no cell.
    pub cell: Option<u32>,
    /// Milliseconds since the last video buffer, or None if none has arrived.
    pub video_idle_ms: Option<u64>,
    /// Same for audio. `None` here while `has_audio` is true means the source
    /// advertised an audio track that never produced a decoded sample.
    pub audio_idle_ms: Option<u64>,
    /// The operator's fader for this source, 0.0 silent through 1.0 unity to a
    /// ceiling of 10.0. Read back off the volume element rather than remembered,
    /// so what the UI shows is what the pipeline is doing.
    #[serde(default = "unity_gain")]
    pub gain: f64,
    /// Muted by the operator. Held apart from the fader so that unmuting returns
    /// the source to where it was rather than to unity.
    #[serde(default)]
    pub muted: bool,
    /// True when this source can be scrubbed. A file can be. A camera, an RTMP
    /// feed or a page cannot, and asking one to is a mistake worth refusing
    /// rather than quietly doing nothing.
    #[serde(default)]
    pub seekable: bool,
    /// Where this source has got to, and how long it runs, in milliseconds.
    /// `None` on anything not seekable, and on a seekable source whose duration
    /// the demuxer has not worked out yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// What to show when this source goes down, when it has a backup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_loss: Option<crate::backup::OnLoss>,
    /// Where it stands with that backup: ready, lost, on the backup, or back
    /// and returning. Present whenever `on_loss` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<crate::backup::BackupState>,
    /// Whatever only this kind of source has: a camera's resolution, a file's
    /// codec, a page's `superimposed` flag, a remote node's name.
    ///
    /// `superimposed` and `audio` used to be fields of this universal shape,
    /// which meant a kind could not report anything without a core release and
    /// every client carried fields that were false for almost every source.
    /// They are written here now, flattened, so the JSON on the wire is exactly
    /// what it was: `superimposed` is still a top level boolean and `audio` is
    /// still a top level object. What changed is that a new kind adds its own
    /// keys without touching this struct.
    #[serde(flatten, default, skip_serializing_if = "extra_is_empty")]
    pub extra: Extra,
}

impl SourceStatus {
    /// Put one kind specific field in the extras, dropping it if it does not
    /// serialise. A field that cannot be written is a bug in the kind, not a
    /// reason to fail a status snapshot the operator is waiting on.
    pub fn put_extra(&mut self, key: &str, value: impl Serialize) {
        match serde_json::to_value(value) {
            Ok(v) => {
                self.extra.insert(key.to_string(), v);
            }
            Err(e) => tracing::warn!(key, ?e, "a source's extra field could not be written"),
        }
    }

    /// Read one back, for a client or a test.
    pub fn extra(&self, key: &str) -> Option<&Value> {
        self.extra.get(key)
    }

    /// True when this website source is running with its media decoded outside
    /// the browser and the page drawn over it.
    pub fn superimposed(&self) -> bool {
        self.extra("superimposed").and_then(|v| v.as_bool()).unwrap_or(false)
    }
}

/// A fader that has never been moved sits at unity. Spelled out as a serde
/// default so a snapshot written before the fader existed parses as a desk with
/// every fader up, which is where those sources actually were.
pub fn unity_gain() -> f64 {
    1.0
}

/// The gains a superimposed source is currently running with.
///
/// 1.0 is unity, 0.0 is silent, and the ceiling is 10.0. Reported rather than
/// remembered: these are read back off the volume elements, so what the UI
/// shows is what the pipeline is doing, including any clamping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SourceAudio {
    /// The page's own sound, which is the commentary and whatever the page
    /// plays itself.
    pub page: f64,
    /// One per video the mixer decodes underneath, in the order the page
    /// handed them over.
    pub media: Vec<f64>,
}

/// What a source's audio controls read back as, which is what the audio
/// endpoint answers with.
///
/// Wider than `SourceAudio` because the fader and the mute apply to every
/// source, while the page and media balance belongs only to a superimposed one.
/// Every number here is read off the elements after the request landed, so a
/// request whose gain was clamped answers with the gain that took effect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SourceAudioState {
    pub gain: f64,
    pub muted: bool,
    /// Absent on anything but a superimposed source, which is the only kind
    /// with separate sounds to balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<f64>>,
}

/// Where a seekable source has got to, which is what the seek endpoint answers
/// with.
///
/// Both numbers are read back off the pipeline after the seek has landed, not
/// taken from the request. A seek snaps to a key unit, so the frame an operator
/// asked for and the frame they got are rarely the same millisecond, and a
/// scrubber drawn from the request would sit a little away from the picture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SourcePositionState {
    pub position_ms: u64,
    /// Absent while the demuxer has not worked the duration out yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OutputStatus {
    pub id: OutputId,
    pub uri_host: String,
    /// False while the address still carries a placeholder a preset wrote in
    /// for somebody to replace, such as `YOUR-STREAM-KEY`. The key itself
    /// never leaves the core, so this is how a client knows to put its own
    /// form up and say "needs a stream key" without ever seeing the key.
    ///
    /// True for an address with no key in it at all, an SRT one for instance,
    /// because there is nothing there for anybody to replace.
    pub has_key: bool,
    pub state: OutputState,
    pub reconnects: u32,
    /// Seconds of encoded data waiting in the pre-muxer queue. A number that
    /// climbs and stays high means the destination cannot keep up.
    pub queue_secs: f64,
    /// Per kind data from whatever plugin owns this output. Empty for the
    /// RTMP outputs the core builds itself.
    /// What this output asked to be made, when it asked: a rendition
    /// request or a preset. Absent means the programme encoder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rendition: Option<crate::rendition::RenditionChoice>,
    /// Why the governor has this output's rendition stopped just now, while
    /// it has. The output stays connected and resumes by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shed: Option<String>,
    /// Why the last attempt to connect failed, while it is not connected.
    /// Cleared once it is live. See `output_error`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<crate::output_error::OutputError>,
    #[serde(flatten, default, skip_serializing_if = "extra_is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MultiviewStatus {
    pub enabled: bool,
    pub width: i32,
    pub height: i32,
    pub cols: u32,
    pub rows: u32,
    /// Cell index to source id, in reading order. Cell 0 is the program return
    /// when it is enabled.
    pub cells: Vec<CellAssignment>,
    /// Frame rate of the mosaic, so the UI can size its own expectations.
    pub fps: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CellAssignment {
    pub index: u32,
    /// None means this cell is the program return.
    pub source: Option<SourceId>,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// An ad break, either armed for a future cue or currently on air.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AdStatus {
    pub uri: String,
    /// Source to return to when the ad ends. None returns to the slate.
    pub return_to: Option<SourceId>,
    /// False while it is prerolled and waiting for its cue.
    pub on_air: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MixerStatus {
    /// Source currently on program, or None while the slate is showing. A
    /// scene of one full canvas item reports that item's source here too, so
    /// anything written against this before scenes existed still reads.
    pub program: Option<SourceId>,
    /// The scene on air, when one was taken by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    pub sources: Vec<SourceStatus>,
    pub outputs: Vec<OutputStatus>,
    pub multiview: MultiviewStatus,
    pub uptime_secs: u64,
    /// Program pipeline running time. Cues are scheduled against this, not
    /// against wall clock, so a client can place a break on a known frame.
    pub running_time_ms: u64,
    pub backend: BackendInfo,
    /// Present while an ad break is armed or running.
    pub ad: Option<AdStatus>,
    /// The programme master, the buses and the cue marks. Left out by a core
    /// that has no audio desk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<crate::buses::AudioStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BackendInfo {
    pub video_decoder: String,
    pub video_encoder: String,
    pub audio_decoder: String,
    pub audio_encoder: String,
    pub hardware_accelerated: bool,
}

/// A take that was a cut, which is what a take was before transitions.
/// Shorthand for the five field variant, for callers and tests that have
/// nothing to say about a transition.
impl Event {
    pub fn took_cut(source: Option<SourceId>, scene: Option<String>, at_running_time_ms: u64) -> Event {
        Event::Took {
            source,
            scene,
            at_running_time_ms,
            transition: None,
            duration_ms: 0,
            transition_id: 0,
        }
    }
}

/// Pushed to every connected UI as it happens.
///
/// The `type` tag is the legacy `/ws` name. `/rpc` sends the same payload
/// under the JSON-RPC method name `event/<name>` from the events table in
/// `api::protocol`, so the two surfaces never carry different data.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A full snapshot. Sent on connect and after any structural change.
    Status(Box<MixerStatus>),
    /// The program source changed. Carries the running time the cut landed on
    /// so the UI can show how close a scheduled take was to its mark.
    Took {
        source: Option<SourceId>,
        /// The scene that was taken, when a scene was named. A bare source id
        /// is shorthand for a one item full canvas scene and leaves this out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scene: Option<String>,
        at_running_time_ms: u64,
        /// How the change was made: `cut`, `fade`, `move`, `stinger` or a
        /// transition plugin's name. Absent on a take from a client written
        /// before transitions, which is a cut.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        transition: Option<String>,
        /// How long the transition takes. 0 for a cut.
        #[serde(default)]
        duration_ms: u64,
        /// The take's own number, which is also the id of the transition it
        /// started. A client watching two takes in quick succession tells them
        /// apart by this rather than by timing.
        #[serde(default)]
        transition_id: u64,
    },
    /// The armed scene changed, or was cleared. Nothing is composited for a
    /// preview until a client asks for one, so this costs a message.
    PreviewChanged { scene: Option<String> },
    SourceStateChanged { source: SourceId, state: SourceState },
    /// A clip's last frame has gone out to the programme. `at_end` is what
    /// it does now, from its `params.at_end`: `repeat`, `hold` or `leave`.
    SourceEnded { source: SourceId, at_end: String },
    /// A source went down and its backup is now drawn in its place, or the
    /// chain moved on to the next backup because the first one is down too.
    SourceBackupOn {
        source: SourceId,
        backup: SourceId,
        /// The transition it went over with: `fade`, `cut` and so on.
        transition: String,
        /// How long the source had been without a picture.
        lost_ms: u64,
    },
    /// The backup is no longer drawn in the source's place. `reason` is
    /// `returned` (it came back and stayed steady), `operator` (somebody
    /// returned it), `cleared` (the rule was taken off) or `backup_down`
    /// (the backup went down too and nothing else could stand in).
    SourceBackupOff { source: SourceId, backup: SourceId, reason: String },
    OutputStateChanged {
        output: OutputId,
        state: OutputState,
        reconnects: u32,
        /// Why it is not connected, as on the output's status. Absent once
        /// it is live, and from a core that does not say.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<crate::output_error::OutputError>,
    },
    /// An ad break started or ended.
    AdBreakChanged { ad: Option<AdStatus> },
    /// Peak level per channel, in dBFS, from the program bus. The mosaic
    /// carries no audio, so this is how an operator confirms that what is
    /// going out actually has sound on it.
    AudioLevel { peak_db: Vec<f64> },
    /// Peak level per channel for one source, in dBFS, measured after the
    /// operator's fader and before the mute. The mosaic carries no audio, so
    /// this is what puts a meter beside each picture.
    SourceAudioLevel { source: SourceId, peak_db: Vec<f64> },
    /// Peak level per channel for one audio bus, in dBFS, after its master.
    BusAudioLevel { bus: String, peak_db: Vec<f64> },
    /// How far through a seekable source has got. Sent a few times a second for
    /// those sources only, because a camera has no position to report and a
    /// scrubber updated twice a minute is worse than no scrubber.
    SourcePosition { source: SourceId, position_ms: u64, duration_ms: Option<u64> },
    /// Something went wrong that the operator should see. `action` is the
    /// button that fixes it, when there is one (see `action.rs`).
    Alert {
        severity: Severity,
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        action: Option<Box<crate::action::ErrorAction>>,
    },
    /// A file in the media library changed: uploaded, deleted, moved,
    /// renamed, tagged, or its conversion moved on. `name` is empty when a
    /// folder was made, moved or removed. The UI refetches the media listing rather than
    /// being sent the whole item, because the listing is the one place a
    /// converted copy gets folded onto its original.
    MediaChanged { name: String, conversion: Option<ConversionState> },
    /// The surface defaults changed: a preset was applied, or an operator set
    /// them by hand. Clients that render a UI re-read them and nothing else
    /// happens; the programme is untouched.
    UiChanged { ui: UiDefaults },
    /// A hook did not get its say: it timed out, or the thing behind it could
    /// not be reached. The take went ahead anyway. See 03 section 8.
    HookBlocked { hook: String, plugin: String, reason: String },
    /// A channel changed: made, renamed, a key made or taken back, a stream
    /// went live, learned its codecs or left.
    ChannelChanged { channel: Box<crate::channels::Channel> },
    /// A channel was removed.
    ChannelRemoved { id: String },
    /// A publisher was turned away, with the reason it was given.
    ChannelRefused { id: String, stream: String, from: String, why: String },
    /// The programme's rendition plan changed.
    RenditionPlan { scope: String, plan: crate::rendition::PlanView },
    /// The governor stopped something to keep what is on air whole.
    GovernorShed { what: String, why: String },
    /// A show that composites says its own health changed: its state or the
    /// kinds of its alarms. The station sends it on as `show.health`.
    Health { health: Box<crate::health::Health> },
    /// A show was added, renamed, started, stopped, died or came back. Sent
    /// by the station, never by a show.
    ShowChanged { show: Box<crate::shows::Show> },
    /// A show was removed.
    ShowRemoved { id: String },
    /// A show's health changed state, or an alarm began or ended.
    ShowHealth { id: String, health: crate::health::Health },
    /// A feed could not be read, or a binding could not write what it read.
    /// Sent on the first failure in a row and not again until it recovers.
    FeedFailed { id: String, binding: Option<String>, error: String, failures: u32 },
    /// A feed or a binding that was failing works again.
    FeedRecovered { id: String, binding: Option<String>, failures: u32 },
    /// A piece the mixer sets up on first use moved on: started, got further
    /// through a download, finished or stopped. See `setup.rs`.
    SetupChanged { setup: Box<crate::setup::SetupStatus> },
    /// The teleprompter was loaded, played, paused, moved or restyled.
    PrompterChanged { state: Box<crate::prompter::PrompterState> },
    /// A prompter script was saved or removed.
    PrompterScriptChanged { changed: crate::prompter::ScriptChanged },
    /// An invite, a guest's state or talkback changed. See `guests.rs`.
    GuestChanged { list: Box<crate::guests::GuestList> },
    /// `fx.assign` changed the default transition or a scene's own.
    FxAssigned { assigned: crate::fx::FxAssignments },
}

/// What a surface starts with: the layout, the theme and the gallery mode.
///
/// Chosen by a preset (`preset.apply`), carried in `core.info` and pushed as
/// `event/ui.changed`. None of it changes what the core does. It exists so the
/// first page a volunteer sees is the one their preset chose rather than the
/// one the last person to use this browser chose. 05 section 3b is where the
/// four gallery modes are defined.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UiDefaults {
    /// The preset that set these, so a surface knows one has been applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// A theme id the surface resolves, for example `dark` or `calm`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// `live`, `snapshot`, `icon` or `label`. Absent means the surface asks
    /// the machine, which is what `gmx doctor` proposes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gallery: Option<String>,
    /// Slot to panels, top to bottom. Empty means the surface's own default.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub layout: std::collections::BTreeMap<String, Vec<String>>,
}

impl UiDefaults {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
    /// Loud enough to page someone. Nothing raises it yet; it is here so the
    /// severity ladder in `protocol.json` is the one 03 section 6 names.
    Critical,
}

/// The canvas every source is scaled onto and every output leaves by.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub struct CanvasInfo {
    pub width: i32,
    pub height: i32,
    /// Frames a second to the nearest whole frame: 30 for 29.97.
    pub fps: i32,
    /// The exact rate as numerator and denominator, when it is not whole:
    /// `[30000, 1001]` for 29.97. Absent for a whole rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps_fraction: Option<[i32; 2]>,
}

/// The ceilings a client should plan against rather than discover by being
/// refused.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Limits {
    /// Largest upload the media endpoint accepts, in bytes.
    pub max_upload_bytes: usize,
    /// Loudest a fader can be asked for. Out of range is clamped to this
    /// rather than refused.
    pub max_gain: f64,
    /// Longest any method blocks before it answers. The tightest client
    /// default in the wild, so nothing here can time out a client that used
    /// its own.
    pub max_call_secs: u64,
    /// Longest `idempotency_key` accepted, in bytes.
    pub max_idempotency_key_bytes: usize,
    /// How many events the bus holds before a slow client is told to resync.
    pub event_queue: usize,
}

/// What the calling token is allowed to do, echoed back so a surface can grey
/// out what it cannot reach instead of discovering it at the first refusal.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TokenInfo {
    pub id: String,
    pub scopes: Vec<String>,
    /// "none" or "required": whether destructive calls need a confirm token.
    pub confirm: String,
    pub rehearsal: bool,
    /// MCP tool profile this token is meant for: "standard", "minimal" or "headend".
    pub profile: String,
}

/// `core.info`: what this core is, what it can do, and where its edges are.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CoreInfo {
    /// Always "godwinmix".
    pub core: String,
    /// The build's own version, as in Cargo.toml.
    pub version: String,
    pub api_level: u32,
    pub api_compatible: u32,
    /// Feature strings a client can branch on: multiview, snapshot, uploads,
    /// mcp, browser, exec-sources, rehearsal, tokens.
    pub features: Vec<String>,
    pub limits: Limits,
    pub canvas: CanvasInfo,
    /// Present when the request carried a token the core recognises.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<TokenInfo>,
    /// Who the call came from: the `source_client` this caller's scene
    /// patches carry, which is what a mirror suppresses its own echo by.
    /// `<token id>.<name>` on /rpc or with `client_id` in the envelope, the
    /// token id alone otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// True when the core was started with `--rehearsal`, which refuses
    /// `output.add` and accepts rehearsal tokens.
    pub rehearsal: bool,
    /// What a surface should start with, when a preset chose it. Absent on a
    /// core no preset has been applied to, which is what puts the welcome
    /// panel up in the reference UI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<UiDefaults>,
    /// True when the core was started with `--supervised` (or
    /// `GODWINMIX_SUPERVISED=1`): a service manager, a container runtime or
    /// the desktop app starts it again after it exits.
    #[serde(default)]
    pub supervised: bool,
    /// Whether `core.restart` brings this core back, so a page can decide
    /// between a Restart button and a sentence.
    #[serde(default)]
    pub restart: RestartInfo,
    /// HTTPS on the control port, when it is on. Absent when `[control.tls]`
    /// is off or the certificate could not be loaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsInfo>,
    /// The mixer's own executable on the machine it runs on. What a surface
    /// writes into an AI agent's configuration, so the command works there
    /// whether or not the binary is on the PATH.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<String>,
    /// When the process answering started, in milliseconds since the Unix
    /// epoch. A different number from one read to the next means the mixer
    /// was restarted in between, which is how a page tells the new mixer from
    /// the old one still letting go of its port.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_ms: Option<u64>,
}

/// `core.info.tls`: what the control port answers HTTPS with.
///
/// Enough for a page to say "open this address, accept the certificate
/// warning once, and check the fingerprint is this one".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TlsInfo {
    /// Where the certificate came from: `self_signed` (made by this mixer) or
    /// `files` (the operator's own, from `[control.tls] cert` and `key`).
    pub source: String,
    /// SHA-256 of the certificate, upper case hex in colon separated pairs,
    /// the way a browser's certificate viewer shows it.
    pub fingerprint: String,
    /// The host names and addresses a self signed certificate was made for.
    /// Empty for an operator's own certificate.
    #[serde(default)]
    pub names: Vec<String>,
    /// `https://` addresses this mixer can be opened at, the LAN one first.
    pub urls: Vec<String>,
    /// SHA-256 of the machine's local certificate authority, which signed a
    /// certificate this mixer made and is what a phone is told to trust. Its
    /// certificate is served at `/ca.crt`. Absent for an operator's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority: Option<String>,
}

/// How a core that exits gets started again.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RestartHow {
    /// Something watches the process and starts it again: systemd, a
    /// container restart policy, or the desktop app.
    Supervised,
    /// Nothing does. It was started by hand, and has to be started again the
    /// same way.
    #[default]
    None,
}

/// `core.info.restart`: can this core be restarted from a client.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct RestartInfo {
    /// True when `core.restart` will bring the core back by itself.
    pub possible: bool,
    pub how: RestartHow,
}

/// `core.restart`: what happened.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RestartAnswer {
    /// True when the core is on its way out and will be started again. False
    /// when nothing would start it again, in which case it keeps running.
    pub restarting: bool,
    pub how: RestartHow,
    /// One sentence for a person: what happens now, or how to restart it.
    pub message: String,
}

/// What every mutating method answers with alongside its result object.
///
/// `replayed` is Stripe's model: a retry with the same `idempotency_key` gets
/// the first call's body back with this set, so a client that timed out and
/// tried again never doubles a take or a source.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MutationMeta {
    /// True when this body came out of the idempotency cache.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replayed: bool,
    /// Whether retrying this exact call is safe and worth doing.
    pub should_retry: bool,
}

/// What a `dry_run: true` call answers with instead of doing the work.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DryRun {
    /// False when the live state already matches what was asked for.
    pub would_change: bool,
    /// One line per change, in the order they would be applied.
    pub diff: Vec<String>,
    /// Echoed so a caller reading a log knows what was being asked.
    pub method: String,
}

/// Placeholders a preset writes into an address, meaning "put the real thing
/// here". Matched without regard to case, so `change-me` covers `CHANGE-ME`.
///
/// The same list `preset::plan` prints its todo lines from. It is repeated
/// here rather than shared because this crate sits underneath the presets and
/// `has_key` is part of the wire contract; a marker added there should be
/// added here too.
pub const KEY_PLACEHOLDERS: &[&str] = &["your-stream-key", "your-key", "change-me"];

/// Whether an address carries a real stream key rather than a placeholder.
///
/// It only looks for the markers. An address with no key in it is not a
/// problem anybody has to fix, so it answers true.
pub fn uri_has_key(uri: &str) -> bool {
    let lower = uri.to_lowercase();
    !KEY_PLACEHOLDERS.iter().any(|marker| lower.contains(marker))
}

/// Strip credentials out of a network address before it goes anywhere near
/// the UI. Stream keys live in the path of most CDN ingest URLs, passwords in
/// the user part of a camera's, and passphrases in the query of an SRT one,
/// so a network address is cut back to its scheme and host.
///
/// A local file is shown whole: a path or a `file://` URI on the mixer's own
/// disk carries no credentials, and it is the only thing that tells two clips
/// apart. Cutting it back as well left every file source listed as "…" over
/// REST and MCP. The same goes for the addresses of things the mixer draws
/// itself (`template:`, `text:`) and a plugin source's type. A command line
/// (`exec:`) can carry a password, so it is hidden.
pub fn safe_uri_label(uri: &str) -> String {
    if uri.trim_start().to_ascii_lowercase().starts_with("exec:") {
        return "exec:…".to_string();
    }
    match uri.split_once("://") {
        Some((scheme, _)) if scheme.eq_ignore_ascii_case("file") => uri.to_string(),
        Some((scheme, rest)) => {
            let hostport = rest.split(['/', '?', '#']).next().unwrap_or(rest);
            let host = hostport.rsplit('@').next().unwrap_or(hostport);
            format!("{scheme}://{host}/…")
        }
        None => uri.to_string(),
    }
}

// Where a media file's conversion to a web safe copy has got to. Carried on
// `event/media.changed`, so it is part of the wire contract even though the
// conversion itself is the engine's business.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConversionPhase {
    Running,
    Done,
    Failed,
}

/// One conversion, in flight or remembered after it finished.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, schemars::JsonSchema)]
pub struct ConversionState {
    pub state: ConversionPhase,
    /// 0.0 to 1.0, position over duration, both read off the pipeline.
    pub progress: f64,
    /// Set only on `failed`, shown to the operator verbatim: "no AAC encoder
    /// available" is worth more than "conversion failed".
    pub error: Option<String>,
    /// The `.web.mp4` name, on `done`.
    pub output: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `extra` map is the seam a source kind fills in. It has to round
    /// trip, sit flat beside the core's own fields, and vanish when empty so
    /// that today's status bytes do not change at all.
    #[test]
    fn per_kind_data_rides_flat_and_disappears_when_empty() {
        let mut s = SourceStatus {
            id: "cam1".into(),
            name: "Camera 1".into(),
            uri: "rtmp://host/live/cam1".into(),
            state: SourceState::Live,
            has_video: true,
            has_audio: true,
            cell: Some(2),
            video_idle_ms: Some(20),
            audio_idle_ms: Some(20),
            gain: 1.0,
            muted: false,
            seekable: false,
            position_ms: None,
            duration_ms: None,
            on_loss: None,
            backup: None,
            extra: Extra::new(),
        };
        let v = serde_json::to_value(&s).unwrap();
        assert!(v.get("extra").is_none(), "an empty extra writes no key at all");

        s.extra.insert("codec".into(), Value::String("h264".into()));
        s.extra.insert("device".into(), serde_json::json!({ "index": 0 }));
        let v = serde_json::to_value(&s).unwrap();
        // Flat, beside `id`, not nested under a wrapper.
        assert_eq!(v["codec"], "h264");
        assert_eq!(v["device"]["index"], 0);
        assert_eq!(v["id"], "cam1");

        let back: SourceStatus = serde_json::from_value(v).unwrap();
        assert_eq!(back.extra.get("codec").unwrap(), "h264");
        // The core's own fields do not leak into extra.
        assert!(!back.extra.contains_key("id"));
        assert!(!back.extra.contains_key("gain"));
    }

    #[test]
    fn an_output_carries_per_kind_data_too() {
        let o = OutputStatus {
            id: "yt".into(),
            uri_host: "rtmp://a.rtmp.youtube.com/…".into(),
            has_key: true,
            state: OutputState::Live,
            reconnects: 0,
            queue_secs: 0.2,
            rendition: None,
            shed: None,
            error: None,
            extra: Extra::new(),
        };
        let v = serde_json::to_value(&o).unwrap();
        assert!(v.get("extra").is_none());
        let o = OutputStatus {
            extra: [("bitrate_kbps".to_string(), Value::from(4500))].into_iter().collect(),
            ..o
        };
        let v = serde_json::to_value(&o).unwrap();
        assert_eq!(v["bitrate_kbps"], 4500);
        let back: OutputStatus = serde_json::from_value(v).unwrap();
        assert_eq!(back.extra.get("bitrate_kbps").unwrap(), 4500);
        assert!(!back.extra.contains_key("queue_secs"));
    }

    #[test]
    fn stream_keys_never_reach_the_ui() {
        assert_eq!(
            safe_uri_label("rtmp://a.rtmp.youtube.com/live2/abcd-secret-key"),
            "rtmp://a.rtmp.youtube.com/…"
        );
        assert_eq!(
            safe_uri_label("rtmp://user:password@ingest.example.com/app/key"),
            "rtmp://ingest.example.com/…"
        );
        assert_eq!(
            safe_uri_label("srt://host:9000?mode=caller&passphrase=hunter22"),
            "srt://host:9000/…"
        );
        assert_eq!(safe_uri_label("exec:ffmpeg -i rtmp://u:pw@h/k"), "exec:…");
    }

    #[test]
    fn a_local_file_keeps_its_path() {
        // A user on a Windows laptop added a clip and every listing showed
        // "…" where its path should be. A path on the mixer's own disk
        // carries no credentials, and it is what tells two clips apart.
        for local in [
            r"C:\Users\me\Videos\my clip.mp4",
            "C:/media/clip.mp4",
            "/media/clip.mp4",
            "clip.mp4",
            "file:///C:/media/clip.mp4",
            "file:///media/clip.mp4",
            "template:news-lower-third",
            "text:",
            "camera/usb-0",
        ] {
            assert_eq!(safe_uri_label(local), local);
        }
    }

    #[test]
    fn a_placeholder_key_is_not_a_key() {
        // What the church preset writes, and the two other spellings a preset
        // may use. Case does not matter.
        assert!(!uri_has_key("rtmp://a.rtmp.youtube.com/live2/YOUR-STREAM-KEY"));
        assert!(!uri_has_key("rtmp://a.rtmp.youtube.com/live2/your-stream-key"));
        assert!(!uri_has_key("rtmp://ingest.example.com/app/CHANGE-ME"));
        assert!(!uri_has_key("rtmp://ingest.example.com/app/YOUR-KEY"));

        // A real key, and an address with no key in it at all. Neither is
        // anything an operator has to go and fix.
        assert!(uri_has_key("rtmp://a.rtmp.youtube.com/live2/abcd-efgh-ijkl-mnop"));
        assert!(uri_has_key("srt://192.168.1.50:9000"));
        assert!(uri_has_key(""));
    }
}
