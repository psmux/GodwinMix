// Generated from protocol.json by clients/gen/generate.py. Do not edit.
//
// Every type, method and event the core describes in `core.api`, as Rust. A
// method added to the core reaches this file by running:
//
//     python3 clients/gen/generate.py
//
// The drift test in tests/generated.rs fails if this file and protocol.json
// have parted company.
//
// String unions (a source state, an output state) are `String` aliases with a
// table of the values this api_level knows, not enums. A core one level ahead
// may send a state this build has never heard of, and a client that refuses to
// parse the whole status document because of one unknown word is worse than
// useless during a show.
#![allow(clippy::all)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::{Client, Result};

pub const API_LEVEL: u32 = 1;
pub const API_COMPATIBLE: u32 = 1;

/// `account.get`: who this call is, in a person's terms.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountInfo {
    /// True when the mixer has at least one account, so the page signs people
    /// in with a username rather than a token.
    pub accounts: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
    /// The account this call signed in as. Absent for a token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// `session` for a sign in, `token` for a bearer token, `open` for a
    /// mixer that asks for nothing.
    pub via: String,
}

/// `account.change_password`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountPasswordRequest {
    pub current: String,
    /// At least 8 characters.
    pub password: String,
}

/// What a write does to a file.
pub type Action = String;
/// The values api_level 1 knows for [`Action`].
pub const ACTION_VALUES: &[&str] = &["create", "merge", "update", "unchanged"];

/// What pressing the button does.
pub type ActionKind = String;
/// The values api_level 1 knows for [`ActionKind`].
pub const ACTION_KIND_VALUES: &[&str] = &["set-config", "install-plugin", "enable-plugin", "open", "retry", "restart", "setup", "copy"];

/// `adbreak.start`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdBreakRequest {
    /// Programme running time to open the break on. Omit to roll now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_running_time_ms: Option<u64>,
    /// Source to rejoin afterwards. Omit to return to whatever is on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_to: Option<String>,
    /// File path or URI of the clip to roll.
    pub uri: String,
}

/// An ad break, either armed for a future cue or currently on air.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdStatus {
    /// False while it is prerolled and waiting for its cue.
    pub on_air: bool,
    /// Source to return to when the ad ends. None returns to the slate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_to: Option<String>,
    pub uri: String,
}

/// `channel.destination.add`. Send a channel's stream on to a platform.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddDestinationRequest {
    /// On by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The channel.
    pub id: String,
    /// The stream key. Write only: no method reads it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What the list calls it. The platform's name when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// youtube, facebook, twitch, custom or srt; or `file` to record the
    /// stream on this machine, or `hls` to serve it as a watch link.
    pub platform: String,
    /// Convert the stream before sending it: `{"preset": "youtube-720p30"}`
    /// or a rendition request written out. Left out, or one the stream
    /// already matches, the stream is sent as it arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    /// The ingest address. Left out, the platform's own; custom and srt need
    /// one. For `file`, a folder on the mixer (the recordings folder when
    /// left out); for `hls`, `hls://` with params such as `?segment_ms=2000`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    /// Which of the channel's streams to send. `*`, the default, is the first
    /// one live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

/// `filter.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddFilterRequest {
    /// The name this filter answers to afterwards. A slug, and yours to pick.
    pub id: String,
    /// The filter's own settings. What goes in here is the filter's business,
    /// not the core's.
    pub params: BTreeMap<String, Value>,
    /// Filter the programme rather than one source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub programme: Option<bool>,
    /// `input` puts it before the proxy boundary, where the thumbnail sees it
    /// too; `programme` puts it on this source's programme branch only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    /// The source to hang it on. Leave it out and set `programme` to filter
    /// everything that goes out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// A filter type id, as `plugin.list` and `core.api` `kinds` report them.
    #[serde(rename = "type")]
    pub r#type: String,
}

/// `scene.item.filter.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddItemFilterRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    pub item: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub params: BTreeMap<String, Value>,
    pub scene: String,
    /// A filter type id, as `plugin.list` reports them.
    #[serde(rename = "type")]
    pub r#type: String,
}

/// `scene.item.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddItemRequest {
    /// What the item shows: `{"source": "cam1"}`, `{"ref": "<scene id>"}` or
    /// `{"graphic": "plugin/id"}`.
    pub content: Value,
    /// A draft id from `scene.edit.begin`, to change a working copy instead of
    /// the live document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    /// How it comes in and goes out when shown or hidden on air:
    /// `{type, edge, duration_ms, easing, on_take}`, as on `scene.item.set`.
    pub enter: Value,
    pub exit: Value,
    /// What to call it. Left out, a source item is named after its source,
    /// because a model reasons about words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub scene: String,
    /// Where it goes. Left out, the next free cell of a grid over what is
    /// already there, so a drop on a scene never needs a dialog.
    pub transform: Value,
    /// `false` adds it hidden, so a graphic can be put on a scene that is on
    /// air and shown later with its `enter`. Left out, it is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
}

/// `output.add`. The id and the URL are the whole of it for an RTMP
/// destination; anything else a kind understands rides in `params`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddOutputRequest {
    /// Stable id for this destination.
    pub id: String,
    /// Reconnect policy: "own" retries quickly, for servers you run; "cdn"
    /// backs off harder, for platforms that penalise hammering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    /// What to make from the programme for this destination: a rendition
    /// request or `{"preset": "youtube-720p30"}` (`rendition.presets` lists
    /// them). Absent means the programme encoder, at no extra cost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<BTreeMap<String, Value>>,
    /// rtmp:// or rtmps:// URL including the stream key. Left out for a
    /// kind with no address of its own, such as `hls/output`, which is
    /// served from the control port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Anything this build does not know a name for.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// `plugin.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddPluginRequest {
    /// Where the plugin comes from. One of: `owner/repo` (a GitHub release,
    /// optionally `@version`), a git URL ending in `.git`, `cargo:name`,
    /// `npm:@scope/name`, `pypi:name`, `oci:ref`, an absolute path to a
    /// directory, or a bare plugin name to look up in the marketplaces.
    pub source: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddSceneRequest {
    /// A colour for every client, the tally and the Stream Deck to agree on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub name: String,
}

/// `source.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddSourceRequest {
    /// Stable id used by `program.take` and `source.remove`. Lowercase
    /// letters, digits and dashes. Derived from the name or the host when
    /// omitted, with a numeric suffix if that is taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// "web" renders the URL as a page in the browser sidecar, the same as
    /// writing `web+` in front of it. "auto" or omitted works the protocol out
    /// from the URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Name shown to an operator. Defaults to the host of the URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Websites only: "auto" lets the mixer decode the page's own video
    /// outside the browser and draw the page over the top, which saves about a
    /// CPU core. "off" is the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superimpose: Option<String>,
    /// Stream URL, file path, or with kind "web" the address of a page.
    pub uri: String,
    /// Anything this build does not know a name for.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// What Preview holds after a Take. See the module.
pub type AfterTake = String;
/// The values api_level 1 knows for [`AfterTake`].
pub const AFTER_TAKE_VALUES: &[&str] = &["same", "swap"];

/// `ext.agent`. `true` takes the default thresholds; an object moves them.
pub type AgentExt = Value;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentStateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<ResponseFormat>,
}

/// The agent tools this mixer knows how to set up.
pub type AgentTool = String;
/// The values api_level 1 knows for [`AgentTool`].
pub const AGENT_TOOL_VALUES: &[&str] = &["other", "claude", "opencode", "pi", "codex", "gemini", "cursor", "vscode"];

/// One condition that holds now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarm {
    /// One sentence for a person: what was measured, and against what.
    pub detail: String,
    pub kind: AlarmKind,
    /// Unix milliseconds when the condition began. For black, freeze and
    /// silence that is when the picture or sound first measured so, not when
    /// the alarm's duration ran out.
    pub since_ms: u64,
}

/// What an alarm is about.
pub type AlarmKind = String;
/// The values api_level 1 knows for [`AlarmKind`].
pub const ALARM_KIND_VALUES: &[&str] = &["no-input", "stall", "black", "freeze", "silence", "cc-errors", "loss", "output-failed", "governor-refused", "shed", "memory"];

/// A show's alarms, as a person sets them from the page. Left out fields
/// keep the measuring side's defaults; a duration of 0 switches that check
/// off.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlarmSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_ms: Option<u64>,
    /// Whether black, freeze and silence are watched at all. Left out: on
    /// for a show without compositing, off for one that composites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeze_ms: Option<u64>,
    /// The peak level under which sound counts as quiet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence_dbfs: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence_ms: Option<u64>,
}

/// The nine alignment keywords, used to place content inside its frame.
pub type Align = String;
/// The values api_level 1 knows for [`Align`].
pub const ALIGN_VALUES: &[&str] = &["top-left", "top-center", "top-right", "center-left", "center", "center-right", "bottom-left", "bottom-center", "bottom-right"];

/// One angle's ring, as it stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AngleStatus {
    /// Bytes of encoded picture and sound held.
    pub bytes: u64,
    /// Frames the angle's encoder could not keep up with and dropped. The
    /// source and the programme lose none.
    pub dropped: u64,
    /// The encoder this angle is written with, or `shared` when it reads the
    /// programme encoder's own output.
    pub encoder: String,
    /// Whole groups of pictures held. The ring drops the oldest one at a time.
    pub gops: u32,
    /// Seconds of picture held, from the oldest keyframe to the newest frame.
    pub held_secs: f64,
    /// The source id, or `programme`.
    pub id: String,
    /// Why this angle holds nothing, when it does not: the source is not
    /// there, or has not sent a picture yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting: Option<String>,
}

/// When a change to a key takes effect.
pub type Applies = String;
/// The values api_level 1 knows for [`Applies`].
pub const APPLIES_VALUES: &[&str] = &["live", "next_source", "restart"];

/// `scene.edit.apply`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplyDraftRequest {
    pub draft: String,
    /// Apply even though the scene changed after the draft was taken, which
    /// replaces those changes with the draft. Without it such an apply is
    /// refused with the changes listed in `data.conflicts`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
}

/// `scene.apply_graphic`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplyGraphicRequest {
    /// Answer with a still of the armed scene as well as the records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<bool>,
    /// The graphic to fill, `ograf/lower-third`.
    pub graphic: String,
    /// Which placement, by the name you gave the item or by its id. Left out,
    /// every placement of this graphic is filled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// Bring it on after filling it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play: Option<bool>,
    /// Take it off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<bool>,
    /// The fields, by name. `scene.item.schema` says which there are.
    pub values: BTreeMap<String, Value>,
}

/// `scene.apply_layout`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplyLayoutRequest {
    /// How long the change takes, in milliseconds. 0 is a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub easing: Option<String>,
    /// A layout name from `scene.layout.list`.
    pub layout: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The scene to apply it to. Left out, a new one is made. Applying onto an
    /// existing scene keeps the item ids, so an animated layout change is a
    /// property ramp rather than a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// The layout's parameters by name: its source slots and its numbers.
    pub values: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplyRequest {
    /// Work out the plan and write nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Take the preset's value wherever the operator already has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    /// Leave the operator's sources and outputs alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_sources: Option<bool>,
    /// A preset name, or a path to a directory holding `gmx-plugin.toml`.
    pub name: String,
}

/// What `preset.apply` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplyResult {
    /// Present when the preset was actually applied.
    pub applied: Value,
    /// True when nothing was written because `dry_run` was set.
    pub dry_run: bool,
    /// The sources and outputs this core picked up without a restart.
    pub live: Vec<String>,
    /// What still needs a restart, in plain words. Empty is the good case.
    pub needs_restart: Vec<String>,
    /// The whole plan, as JSON. The same object `preset.list` rows point at.
    pub plan: Value,
}

/// A file the collection carries with it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asset {
    /// Relative to the collection root, always.
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// Whether the item's source is heard. A source is audible when any live item
/// of it says so, which is OBS's behaviour and changes no pad topology.
pub type Audio = String;
/// The values api_level 1 knows for [`Audio`].
pub const AUDIO_VALUES: &[&str] = &["follow", "always", "never"];

pub type AudioCodec = String;
/// The values api_level 1 knows for [`AudioCodec`].
pub const AUDIO_CODEC_VALUES: &[&str] = &["aac", "opus", "mp3", "ac3", "pcm", "other"];

/// One sound card a bus can be played on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioDevice {
    /// The platform's sound API, when it says: `osxaudio`, `wasapi2`,
    /// `pulse`, `alsa`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    /// The id `device` takes, the most stable thing the platform says about it.
    pub id: String,
    /// Its number in this list, which `device` also takes.
    pub index: i64,
    pub name: String,
}

/// `audio.device.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioDeviceList {
    pub devices: Vec<AudioDevice>,
}

/// `source.audio.set` takes an id as well as the levels: the id comes off the
/// path on REST and out of the params on `/rpc`, and both land in one object.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSetParams {
    /// The operator's fader for the whole source, 0.0 to 10.0. Omit to leave
    /// it where it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    /// Source id.
    pub id: String,
    /// Gain per video underneath, by position. A null entry, or a list shorter
    /// than the number of videos, leaves those alone: `[null, 0.0]` silences
    /// the second video and touches nothing else.
    pub media: Vec<Option<f64>>,
    /// Mute the whole source. Held apart from the fader, so unmuting comes
    /// back to the level that was set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    /// Gain on a superimposed page's own sound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<f64>,
}

/// A sound as it is.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioShape {
    /// 0 when unknown.
    pub bitrate_kbps: u32,
    pub channels: u8,
    pub codec: AudioCodec,
    pub sample_rate: u32,
}

/// The audio desk as `audio.bus.list` and the status snapshot report it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioStatus {
    pub buses: Vec<BusStatus>,
    /// The sources marked cue, in the order they were marked.
    pub cue: Vec<String>,
    pub master: MasterConfig,
}

/// The audio an output wants. Every field left out is taken from the source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioWant {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<AudioCodec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    /// The first sound track alone (when left out), or every one the source
    /// carries, each converted on its own at its own channel count unless
    /// `channels` says otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracks: Option<Tracks>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackendInfo {
    pub audio_decoder: String,
    pub audio_encoder: String,
    pub hardware_accelerated: bool,
    pub video_decoder: String,
    pub video_encoder: String,
}

/// An input's backup: an input with no backup of its own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<u16>,
    pub uri: String,
}

/// Where a source with a backup stands.
pub type BackupPhase = String;
/// The values api_level 1 knows for [`BackupPhase`].
pub const BACKUP_PHASE_VALUES: &[&str] = &["ready", "lost", "on_backup", "returning", "main_back"];

/// `source.backup.return` and `source.backup.stay`: the source by id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupRequest {
    /// The source that went down, not its backup.
    pub id: String,
}

/// `backup` on a source's status, present when it has `on_loss`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupState {
    /// How long this source has had no picture, while it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lost_ms: Option<u64>,
    /// True while the outage is the source's first connection: it has not
    /// been live since it was added, and has gone past
    /// `stall.connect_timeout_secs` or failed. "Has not connected yet"
    /// rather than "lost".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub never_live: Option<bool>,
    pub phase: BackupPhase,
    /// In `returning`, how long until the source goes back on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_in_ms: Option<u64>,
    /// The source drawn in this one's place, while one is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub showing: Option<String>,
    /// In `lost`, how long until the backup goes on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_in_ms: Option<u64>,
    /// Something the operator should know, such as the backup being down
    /// too, in a sentence that says what happens because of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// `scene.item.bind`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BindRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    pub item: String,
    /// An expression over the collection's params and `W`, `H`. An empty
    /// string takes the binding off.
    pub param: String,
    /// A geometry path such as `frame.w` or `position.x`.
    pub prop: String,
    pub scene: String,
}

/// `feed.binding.add`: the fields of [`BindingSpec`], with anything else refused.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BindingAddRequest {
    /// The feed it reads.
    pub feed: String,
    /// A slug. Never changes. Made from the target when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// A path into the fetched document. See [`BindingSpec`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    pub to: BindingTarget,
}

/// `feed.binding.set`: only what is named changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BindingSetRequest {
    pub id: String,
    /// An empty string takes the join away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    /// 0 takes the limit away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<String>,
    /// An empty string takes the template away.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<BindingTarget>,
}

/// A binding with what it last wrote.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BindingStatus {
    /// The feed it reads.
    pub feed: String,
    /// A slug. Never changes.
    pub id: String,
    /// For a list: join it into one string with this between the elements.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_write: Option<String>,
    /// For a list: keep the first this many.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// A path into the fetched document: `items[].title`, `data.home.score`,
    /// `rows[0].Name`, or a JSON pointer starting `/`. Empty is the whole
    /// document. `[]` takes every element of a list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<String>,
    /// Words with `{path}` holes filled from what `select` picked (from each
    /// element, for a list): `{home} {home_score} : {away_score} {away}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    pub to: BindingTarget,
    pub value: Value,
    /// Writes since the core started. A feed that has not changed adds none.
    pub writes: u64,
}

/// Where a binding writes. One of three shapes.
pub type BindingTarget = Value;

/// OBS's blend enum, so an import carries across unchanged.
pub type Blend = String;
/// The values api_level 1 knows for [`Blend`].
pub const BLEND_VALUES: &[&str] = &["normal", "add", "screen", "multiply", "lighten", "darken", "subtract"];

/// How media crosses between a node and the core.
pub type BridgeTransport = String;
/// The values api_level 1 knows for [`BridgeTransport`].
pub const BRIDGE_TRANSPORT_VALUES: &[&str] = &["rtp", "srt", "whip"];

/// What a batch costs, priced by the governor without taking anything.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BulkPlan {
    /// The input every rendition was priced against, because an input's
    /// shape is known only once it arrives.
    pub assumed_input: String,
    /// Every rendition of the shows that fit, summed. Copies cost nothing.
    pub cost: Cost,
    /// Whether every show of the batch fits.
    pub fits: bool,
    /// What the machine has free now.
    pub have: Cost,
}

/// What an importer is told before it reads the document.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bundle {
    /// Every file carried, by the path inside the bundle.
    pub assets: Vec<BundleAsset>,
    /// The envelope version. See [`BUNDLE_VERSION`].
    pub bundle_version: u32,
    pub canvas: Canvas,
    /// The collection's own stable id, repeated here so a listing can be read
    /// without unpacking the document.
    pub id: Id,
    pub name: String,
    /// Every plugin this collection needs, with the version range that will
    /// do. An importer that has none of them still gets the geometry.
    pub requires: Vec<Requirement>,
    /// What could not be carried, one line each, so a partial export is
    /// visible rather than silent.
    pub skipped: Vec<String>,
    /// The build that wrote it, for a bug report.
    pub written_by: String,
}

/// One file carried in the bundle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BundleAsset {
    /// The asset id in the document.
    pub id: Id,
    /// Relative to the bundle root, forward slashes. Never absolute: see the
    /// head of this module.
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

/// One bus: a mix of its own beside the programme.
///
/// Three kinds, decided by two keys. With neither, it carries each source at
/// the level its `sends` give it (a source with no send is not on it). With
/// `minus`, it is the programme as heard, without that one source: a guest's
/// return. With `cue`, it carries the sources marked cue at unity, and the
/// programme while nothing is marked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BusConfig {
    /// Make this the cue bus.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cue: Option<bool>,
    /// Play the bus on a sound card here: `default`, a device name, its id,
    /// or its number in `audio.device.list`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// The bus master, 0.0 to 10.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    /// A slug: `monitor`, `guest-return`, `recording-b`.
    pub id: String,
    /// Make this bus the programme without this source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    /// What the desk shows. The id when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Level per source id, 0.0 to 10.0, after the source's own fader and
    /// mute. Read only on a bus with neither `minus` nor `cue`.
    pub sends: BTreeMap<String, Value>,
}

/// `audio.bus.remove`, and anything else that names one bus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BusIdRequest {
    pub id: String,
}

/// `audio.bus.set`. Only what is named moves. `device: ""` stops playing it
/// on a sound card, and `minus: ""` makes a mix minus bus an ordinary one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BusSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// One bus and what is using it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BusStatus {
    /// Make this the cue bus.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cue: Option<bool>,
    /// Play the bus on a sound card here: `default`, a device name, its id,
    /// or its number in `audio.device.list`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// The device it is playing on, once it opened, or why it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_state: Option<String>,
    /// The bus master, 0.0 to 10.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    /// A slug: `monitor`, `guest-return`, `recording-b`.
    pub id: String,
    /// `sends`, `minus` or `cue`.
    pub kind: String,
    /// Where to hear it in a browser: `/pcm/bus:<id>` or `/opus/bus:<id>`.
    pub listen: String,
    /// Make this bus the programme without this source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    /// What the desk shows. The id when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The outputs that take their sound from this bus.
    pub outputs: Vec<String>,
    /// Level per source id, 0.0 to 10.0, after the source's own fader and
    /// mute. Read only on a bus with neither `minus` nor `cue`.
    pub sends: BTreeMap<String, Value>,
}

/// `governor.calibrate`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalibrateRequest {
    /// Measure even though something is on air. The measurement takes a few
    /// seconds of every core and can cost what is on air frames.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalibrateResult {
    pub started: bool,
}

/// The output raster. One per collection in this release; 11 section 1 leaves
/// room for several.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Canvas {
    pub fps: u32,
    pub height: u32,
    pub width: u32,
}

/// The canvas every source is scaled onto and every output leaves by.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasInfo {
    /// Frames a second to the nearest whole frame: 30 for 29.97.
    pub fps: i32,
    /// The exact rate as numerator and denominator, when it is not whole:
    /// `[30000, 1001]` for 29.97. Absent for a whole rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps_fraction: Option<Vec<i32>>,
    pub height: i32,
    pub width: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CellAssignment {
    pub h: i32,
    pub index: u32,
    /// None means this cell is the program return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub w: i32,
    pub x: i32,
    pub y: i32,
}

/// `channel.certificate.generate`: a self signed certificate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CertificateGenerateRequest {
    /// Host names and addresses it is for. Defaults to this machine's
    /// address, `localhost` and `127.0.0.1`.
    pub names: Vec<String>,
}

/// The certificate RTMPS answers with. The private key never leaves the core.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CertificateInfo {
    /// When it was set, RFC 3339 in UTC.
    pub created: String,
    /// SHA-256 of the certificate, as colon separated hex, to compare with
    /// what an encoder shows.
    pub fingerprint: String,
    /// The names it was made for, for a self signed one.
    pub names: Vec<String>,
    /// `uploaded`, or `self_signed` for one the mixer made.
    pub source: String,
}

/// `channel.certificate.set`: a certificate and its private key, as PEM.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CertificateSetRequest {
    /// The certificate, and any chain after it, as PEM.
    pub cert: String,
    /// Its private key, as PEM.
    pub key: String,
}

/// One thing an import does or would do.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    /// `add`, `replace`, `remove`, `keep`, `rename`, `set`, `wait`, `skip` or `missing`.
    pub action: String,
    /// The id, key, scene name or clip name, as the file has it.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `setting`, `source`, `output`, `channel`, `scene` or `media`.
    pub part: String,
    /// The new id or name, for a rename.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// A named place encoders publish to, over every protocol it has switched on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Channel {
    /// The RTMP application name: the path segment after the port.
    pub app: String,
    /// A stream that goes live becomes a mixer source by itself.
    pub auto_source: bool,
    /// Where the channel's streams are sent on to, with what each is doing.
    /// Changed by `channel.destination.*`.
    pub destinations: Vec<Destination>,
    /// Off turns every publisher away with a sentence saying so.
    pub enabled: bool,
    /// What gives the channel its picture, and how that is going. A channel
    /// made before feeds existed is fed by an encoder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<ChannelFeed>,
    /// A slug, and never changes once the channel exists.
    pub id: String,
    pub key_mode: KeyMode,
    /// The keys as hints, never the key itself: a read token sees only these.
    pub keys: Vec<ChannelKey>,
    /// Links its viewers can click on its watch page. Changed by
    /// `channel.link.*`.
    pub links: Vec<ChannelLink>,
    /// What a person calls it.
    pub name: String,
    /// The protocols it takes publishers over, besides RTMPS.
    pub protocols: Vec<ChannelProtocol>,
    pub publish: ChannelPublish,
    /// RTMPS, on a port of its own, when a person has turned it on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtmps: Option<Rtmps>,
    /// Live streams, and streams that left while a scene still holds their
    /// source.
    pub streams: Vec<ChannelStream>,
}

/// `channel.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelAddRequest {
    /// The application name encoders put after the port, as they already
    /// type it: `Church`, or `Youth Hall`. Defaults to a slug of the name.
    /// Matched without regard to case, so two channels cannot differ only in
    /// case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_source: Option<bool>,
    /// What feeds it. An encoder when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<FeedRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_mode: Option<KeyMode>,
    pub name: String,
    /// Defaults to RTMP alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocols: Option<Vec<ChannelProtocol>>,
    /// The first key's secret, when encoders already send one (the password
    /// after `?psk=`): 6 to 128 letters, digits, `-`, `_`, `.`, `~` or single
    /// spaces between them. Left out, the mixer makes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}

/// `headend.channel.add`: one channel or many, made in one go.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelAddRequest2 {
    pub channels: Vec<HeadendChannel>,
    /// True: check them and price them, and make nothing. Left out: false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

/// What `channel.add` answers: the channel and its first key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelAdded {
    pub channel: Channel,
    pub key: NewKey,
}

/// A channel's backup input: an input with no backup of its own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelBackup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    pub params: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<u16>,
    pub uri: String,
}

/// `headend.channel.bulk`: the same change to many channels.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelBulkRequest {
    /// With `profile` `custom`: the conversion every one of them takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<TranscodeProfile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Put every one of them on this GPU, or `"auto"` to spread them over
    /// every card by load. `auto` places them again at once, which restarts
    /// the ones that move.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<GpuPick>,
    /// Join every multicast input on this card. Empty: the default route's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    pub names: Vec<String>,
    /// A profile for every one of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Every one of them takes these picture settings over its profile's
    /// (see `HeadendChannel.video_overrides`), in place of any it had. `{}`
    /// clears them, so each takes its profile as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_overrides: Option<VideoWant>,
}

/// What an add, an update or a removal did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelChange {
    /// The channels made, changed or removed, by name.
    pub done: Vec<String>,
    pub dry_run: bool,
    /// Each one that was not, with why. `index` is its place in the request.
    pub refused: Vec<ShowRefused>,
    /// Channels whose show had to be made again (input or conversion moved).
    pub restarted: Vec<String>,
}

/// A channel as `headend.channel.list` answers it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelEntry {
    pub channel: HeadendChannel,
    /// Set for a channel that came from the followed file and was edited
    /// here: the file it no longer follows. `headend.channel.follow` hands
    /// it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detached_from: Option<String>,
    /// Set for a stream of the Flussonic config this station follows: the
    /// file. An edit here takes the channel out of the file's hands (see
    /// `headend.channel.update`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follows: Option<String>,
    /// The GPU its conversion runs on now, once planned on one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_gpu: Option<u32>,
    /// The show it runs as, once made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
}

/// A channel's feed as a list shows it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelFeed {
    /// What went wrong last, in words, while it is not live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub kind: FeedKind,
    /// The output in that show that publishes the programme here, for
    /// `programme`: `to-channel-<channel id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// When a pull that dropped is tried next, in milliseconds from now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_in_ms: Option<u64>,
    /// The show whose programme feeds it, for `programme`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
    pub state: FeedState,
    /// Scheme, host and port of the pull address, for `pull`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri_host: Option<String>,
}

/// The channel's HLS output, which every channel has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelHls {
    /// `open` (the default): no viewer key, answered on loopback and private
    /// addresses only, for a gateway or cache that checks its own. `keyed`:
    /// a viewer key in every link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
    /// The longest a segment may be, in milliseconds. Cut at a keyframe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_ms: Option<u32>,
    /// `both` (MPEG-TS and CMAF, the default), `ts` or `cmaf`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<String>,
    /// Seconds of segments kept in the playlist. Left out: the packager's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<u32>,
}

/// Where a channel's programme comes from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelInput {
    /// A second input, taken when this one stops and let go when it comes
    /// back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<ChannelBackup>,
    /// The network card a multicast group is joined on, by name or by one
    /// of its IPv4 addresses. Left out: the one the default route uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    /// Further params the input takes, as `docs/reference/direct-inputs.md`
    /// lists them: `passphrase` and `latency_ms` for SRT, `transport` for
    /// RTSP, `stall_ms` and `return_ms` for the switch to the backup.
    pub params: BTreeMap<String, Value>,
    /// The MPEG-TS program number to take from a feed that carries several.
    /// Left out: the first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<u16>,
    /// The address, as a direct show's input takes it: `udp://@239.0.0.1:5000`
    /// (multicast), `udp://0.0.0.0:5000` (unicast to this machine),
    /// `rtp://@239.0.0.1:5000`, `srt://192.0.2.10:9000`, `srt://@:9000`,
    /// `rtmp://host/app/key`, `rtsp://192.0.2.20/stream1`,
    /// `https://example.com/live/index.m3u8` or `file:///clips/loop.ts`.
    pub uri: String,
}

/// One key, as a list shows it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelKey {
    /// When it was made, RFC 3339 in UTC.
    pub created: String,
    /// The last four characters, so a person can tell two keys apart.
    pub hint: String,
    pub id: String,
    /// True when a person typed the secret (`secret` on `channel.add` or
    /// `channel.key.add`), usually to keep a password their encoders already
    /// send; false when the mixer made it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imported: Option<bool>,
    pub label: String,
}

/// `channel.key.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelKeyAddRequest {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The secret to keep, when encoders already send one. The same rule as
    /// `secret` on `channel.add`. Left out, the mixer makes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
}

/// `channel.key.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelKeyRemoveRequest {
    pub id: String,
    pub key: String,
}

/// `channel.key.reveal`: one key of one channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelKeyRevealRequest {
    pub id: String,
    pub key: String,
}

/// One link on a channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelLink {
    /// A slug made from the label, unique on its channel.
    pub id: String,
    /// What the button says: `Give online`, `Order of service`.
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<LinkPlace>,
    /// Whether viewers see it now.
    pub shown: bool,
    /// Where it goes. Always `http://` or `https://`.
    pub url: String,
}

/// `channel.link.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelLinkAddRequest {
    /// The channel.
    pub id: String,
    pub label: String,
    /// `below` the player (the default) or `over` it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<LinkPlace>,
    /// Shown to viewers straight away. True when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<bool>,
    /// An `http://` or `https://` address.
    pub url: String,
}

/// `channel.link.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelLinkRemoveRequest {
    /// The channel.
    pub id: String,
    /// The link's id.
    pub link: String,
}

/// `channel.link.set`: only what is named moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelLinkSetRequest {
    /// The channel.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The link's id, from `channel.link.list`.
    pub link: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<LinkPlace>,
    /// Show it to viewers, or hide it, without forgetting it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// What `channel.link.*` answers: the channel's links, in the order a viewer
/// sees them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelLinks {
    pub channel: String,
    pub links: Vec<ChannelLink>,
}

/// `channel.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelList {
    /// The certificate RTMPS answers with, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate: Option<CertificateInfo>,
    pub channels: Vec<Channel>,
    /// The addresses an encoder can reach this machine at, first one first.
    pub hosts: Vec<String>,
    /// Every listener a channel needs, open or not, and why: the ports this
    /// mixer has open for ingest, and the channels each is open for.
    pub listeners: Vec<Listener>,
    pub rtmp: RtmpInfo,
}

/// `headend.channel.remove` and `headend.channel.follow`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelNames {
    pub names: Vec<String>,
}

/// One output beside the HLS one: a UDP multicast or unicast out, an SRT
/// or RTMP push.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelOutput {
    /// True: sent as the input comes, whatever the channel's profile. Left
    /// out: the same conversion as the HLS output.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy: Option<bool>,
    /// A slug, unique in the channel. Left out: `push-1`, `push-2` in order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `udp://239.0.1.1:5000`, `srt://192.0.2.30:9000`, `rtmp://host/app/key`.
    pub uri: String,
}

/// A way a publisher reaches a channel. RTMPS is `Rtmps`, set apart
/// because it has a port of its own.
pub type ChannelProtocol = String;
/// The values api_level 1 knows for [`ChannelProtocol`].
pub const CHANNEL_PROTOCOL_VALUES: &[&str] = &["rtmp", "srt", "whip"];

/// Where an encoder is pointed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelPublish {
    /// The same for every protocol the channel has on, RTMP first.
    pub addresses: Vec<PublishAddress>,
    /// `<server>/main?psk=<key>`, with `<key>` left for the person to fill.
    pub example: String,
    /// `rtmp://<first address>:<port>/<app>`.
    pub server: String,
}

/// What `channel.remove` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelRemoved {
    pub removed: String,
}

/// `channel.set`: only what is named moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_source: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// What feeds it: this mixer's programme, an encoder, or a pull.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<FeedRequest>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_mode: Option<KeyMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Which protocols it takes, as a whole list: `["rtmp", "srt"]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocols: Option<Vec<ChannelProtocol>>,
    /// RTMPS on or off, and its port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtmps: Option<Rtmps>,
}

/// One stream on a channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelStream {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<StreamAudio>,
    /// Whole GOPs readers of it have lost by falling behind, this session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped_gops: Option<u64>,
    /// The publisher's address.
    pub from: String,
    /// The id of the key that let it in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub name: String,
    /// How it arrived: `rtmp`, `rtmps`, `srt`, `whip`, or `pull` for a
    /// stream the channel pulled itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    /// Where a mixer on this machine reads it: the listener's own port on
    /// loopback. Any show adds it as a source with `source.add {type:
    /// "ingest/rtmp", relay, stream: "<app>/<name>"}`, and every show that
    /// does reads the one stream the station received.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay: Option<String>,
    /// When it last went live, in milliseconds since 1970.
    pub since_ms: u64,
    /// The mixer source it feeds, when it feeds one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Why the mixer would not make this stream a source, while it will not:
    /// the stream is in, and nothing in a scene can show it. Gone once it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_error: Option<String>,
    /// `live`, or `idle` for one that left while a scene holds its source.
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<StreamVideo>,
}

/// `channel.thumbnail`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelThumbnailRequest {
    /// The channel.
    pub id: String,
    /// Which of its streams. The first live one when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    /// Pixels across, 16 to 640, made even. 320 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `headend.channel.update`: one channel, replaced whole.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelUpdateRequest {
    /// What it becomes. A different `name` renames it, which changes its
    /// public path and makes its show again.
    pub channel: HeadendChannel,
    /// The channel's name now.
    pub name: String,
}

/// One key this call changed, and when the change takes effect.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigChanged {
    pub applies: Applies,
    pub key: String,
    /// Said when something outside the file wins over it, such as `--bind`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigGetRequest {
    /// Only these dotted keys. Empty or absent is every key.
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigGetResult {
    pub keys: Vec<ConfigKey>,
    /// Every key whose new value waits for a restart, whichever keys were asked for.
    pub needs_restart: Vec<String>,
    /// The config file these values are read from and written to.
    pub path: String,
}

/// One setting as `config.get` reports it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigKey {
    pub applies: Applies,
    pub default: Value,
    /// Dotted, as in `program.video_bitrate_kbps`.
    pub key: String,
    /// What wins over the file for this key, when something does: `--bind`,
    /// or `GODWINMIX_TOKEN` in the core's environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overridden_by: Option<String>,
    /// True when the file differs from what the running core uses and only a
    /// restart will close the gap.
    pub pending: bool,
    pub secret: bool,
    /// For a secret: whether one is set. The value itself is never sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<bool>,
    /// `file` when the key is written in the config file, `default` when not.
    pub source: String,
    /// What the config file says, or the default when it says nothing. Always
    /// null for a secret.
    pub value: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigResetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Dotted keys to take out of the config file, so their defaults apply.
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigSetRequest {
    /// Check everything and write nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Dotted key to new value: `{"program.video_bitrate_kbps": 4500}`. Null
    /// puts a key back to its default. For a secret, the sentinel
    /// `"__secret__"` means leave it as it is, and an empty string clears it.
    pub values: BTreeMap<String, Value>,
}

/// What `config.set` and `config.reset` answer with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigSetResult {
    /// Keys from this call in force now.
    pub applied: Vec<String>,
    /// Every key this call changed, each with its `applies`.
    pub changed: Vec<ConfigChanged>,
    /// True when nothing was written because `dry_run` was set.
    pub dry_run: bool,
    /// Every key, from this call or an earlier one, whose new value waits for
    /// a restart. Empty is the good case.
    pub needs_restart: Vec<String>,
    /// Keys from this call every source added or rebuilt from now on uses.
    pub next_source: Vec<String>,
    /// The config file written to.
    pub path: String,
    /// Secrets sent back as the sentinel, so left as they were.
    pub unchanged: Vec<String>,
}

/// Whether destructive calls need a confirm round trip first.
pub type ConfirmPolicy = String;
/// The values api_level 1 knows for [`ConfirmPolicy`].
pub const CONFIRM_POLICY_VALUES: &[&str] = &["none", "required"];

/// How the bytes leave. Decides which codecs are allowed: FLV carries H.264
/// (and HEVC and AV1 in enhanced RTMP), WebRTC wants VP8, VP9, H.264 or AV1.
pub type Container = String;
/// The values api_level 1 knows for [`Container`].
pub const CONTAINER_VALUES: &[&str] = &["flv", "mpeg-ts", "mp4-fragmented", "mkv", "hls", "ll-hls", "dash", "rtp", "webrtc"];

pub type ConversionPhase = String;
/// The values api_level 1 knows for [`ConversionPhase`].
pub const CONVERSION_PHASE_VALUES: &[&str] = &["running", "done", "failed"];

/// One conversion, in flight or remembered after it finished.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversionState {
    /// Set only on `failed`, shown to the operator verbatim: "no AAC encoder
    /// available" is worth more than "conversion failed".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The `.web.mp4` name, on `done`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// 0.0 to 1.0, position over duration, both read off the pipeline.
    pub progress: f64,
    pub state: ConversionPhase,
}

/// `core.info`: what this core is, what it can do, and where its edges are.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CoreInfo {
    pub api_compatible: u32,
    pub api_level: u32,
    pub canvas: CanvasInfo,
    /// Who the call came from: the `source_client` this caller's scene
    /// patches carry, which is what a mirror suppresses its own echo by.
    /// `<token id>.<name>` on /rpc or with `client_id` in the envelope, the
    /// token id alone otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Always "godwinmix".
    pub core: String,
    /// The mixer's own executable on the machine it runs on. What a surface
    /// writes into an AI agent's configuration, so the command works there
    /// whether or not the binary is on the PATH.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executable: Option<String>,
    /// Feature strings a client can branch on: multiview, snapshot, uploads,
    /// mcp, browser, exec-sources, rehearsal, tokens.
    pub features: Vec<String>,
    pub limits: Limits,
    /// True when the core was started with `--rehearsal`, which refuses
    /// `output.add` and accepts rehearsal tokens.
    pub rehearsal: bool,
    /// Whether `core.restart` brings this core back, so a page can decide
    /// between a Restart button and a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart: Option<RestartInfo>,
    /// When the process answering started, in milliseconds since the Unix
    /// epoch. A different number from one read to the next means the mixer
    /// was restarted in between, which is how a page tells the new mixer from
    /// the old one still letting go of its port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_ms: Option<u64>,
    /// True when the core was started with `--supervised` (or
    /// `GODWINMIX_SUPERVISED=1`): a service manager, a container runtime or
    /// the desktop app starts it again after it exits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervised: Option<bool>,
    /// HTTPS on the control port, when it is on. Absent when `[control.tls]`
    /// is off or the certificate could not be loaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsInfo>,
    /// Present when the request carried a token the core recognises.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<TokenInfo>,
    /// What a surface should start with, when a preset chose it. Absent on a
    /// core no preset has been applied to, which is what puts the welcome
    /// panel up in the reference UI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<UiDefaults>,
    /// The build's own version, as in Cargo.toml.
    pub version: String,
}

/// What running one piece of work costs, in units the governor adds up.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cost {
    /// Thousandths of one CPU core. 1000 is one whole core.
    pub cpu_millicores: u32,
    /// Share of one hardware device, in thousandths of what it can do, when
    /// the work runs on one.
    pub device_millis: u32,
    /// Hardware encoder sessions held (consumer NVIDIA cards cap these).
    pub device_sessions: u32,
    /// Bytes per second out of the machine, in kbit/s.
    pub egress_kbps: u32,
    /// Resident memory the work adds, in MiB.
    pub memory_mib: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CpuUse {
    pub cores: u32,
    /// What a station's processes cost now, read when asked: its own, every
    /// show process and every plugin it started. Left out by a single
    /// process core and where another process's CPU cannot be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured_millicores: Option<u32>,
    pub room_millicores: u32,
    pub used_millicores: u32,
}

/// The scene `scene.create_from` made, and what it did on the way.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CreateFromAnswer {
    /// Sources this call added for files it was given.
    pub added: Vec<String>,
    pub canvas: Canvas,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// What `scene.validate` would say about it, so a client shows a warning
    /// without asking again.
    pub findings: Vec<Finding>,
    /// Where each item actually lands, after groups are flattened and
    /// references resolved. Bottom of the stack first, which is the order the
    /// compositor takes them in.
    pub geometry: Vec<Geometry>,
    pub id: Id,
    /// For a keyed layout, the colour written on the key: "#rrggbb", or
    /// "auto" when no still of the camera could be had.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// "given", "guessed" or "auto", beside `key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_from: Option<String>,
    pub name: String,
    /// The scene's own record and one per item, parents before children.
    pub records: Vec<Record>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CreateFromRequest {
    /// A layout name from `scene.layout.list`. Left out, the number of sources
    /// picks one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Values for the layout's own settings, by name, as `scene.layout.list`
    /// lists them: for `virtual-set`, `key` ("auto" or "#rrggbb"),
    /// `presenter_scale` and `presenter_x`. A keyed layout with no `key`
    /// guesses the colour from the camera. `screen` says what is behind the
    /// presenter: "green" (the default), "blue", or "none", which cuts the
    /// person out with a model and needs no screen at all.
    pub settings: BTreeMap<String, Value>,
    /// What to lay out, in slot order. Each is a source id, a file name from
    /// the media library, or a path or URL to a picture or clip; a file becomes
    /// a source the first time and is reused after that.
    pub sources: Vec<String>,
}

/// How much of the content's own pixels to trim, normalised 0 to 1 so it
/// survives a canvas change. vMix and CasparCG do this; OBS crops in pixels,
/// which is why an OBS collection moved from 1080p to 720p loses its crops.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crop {
    pub bottom: f64,
    pub left: f64,
    pub right: f64,
    pub top: f64,
}

/// `audio.cue.set`: mark or clear one source for the cue bus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CueSetRequest {
    pub cue: bool,
    /// Clear every other mark first, so only this source is heard: solo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solo: Option<bool>,
    pub source: String,
}

/// `filter.cutout`. A page asks while a cutout it can see is new, so it can
/// say the cutout is on its way rather than show a camera that looks as if
/// nothing happened.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CutoutReadiness {
    /// Why the last cutout that failed could not start, until one starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Cutouts whose model is opening or has not answered a frame yet. Each
    /// draws nothing of the camera until it has. Preview's copy of a scene counts
    /// as well as the programme's.
    pub preparing: i64,
    /// Cutouts cutting the person out now.
    pub running: i64,
}

/// Whether an interlaced picture is made progressive.
pub type Deinterlace = String;
/// The values api_level 1 knows for [`Deinterlace`].
pub const DEINTERLACE_VALUES: &[&str] = &["auto", "off", "on"];

/// How a deinterlace makes the lines of the field it does not have.
pub type DeinterlaceMethod = String;
/// The values api_level 1 knows for [`DeinterlaceMethod`].
pub const DEINTERLACE_METHOD_VALUES: &[&str] = &["yadif", "greedyh", "linear"];

/// What an imported `transcoder deinterlace=false` does.
pub type DeinterlaceMode = String;
/// The values api_level 1 knows for [`DeinterlaceMode`].
pub const DEINTERLACE_MODE_VALUES: &[&str] = &["auto", "file"];

/// One destination as a client sees it. The key never appears: `has_key`
/// says whether there is one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Destination {
    pub enabled: bool,
    /// What went wrong last, in words a person can act on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The file a recording destination is writing, or wrote last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<RecordingFile>,
    pub has_key: bool,
    /// A slug, unique within its channel: `youtube`, `youtube-2`.
    pub id: String,
    /// What is going out, in kbit/s, sound and container included. A
    /// channel's destination averages it over the last four seconds, two
    /// keyframe intervals at 2 s; others over the last second.
    pub kbps: u32,
    /// The key's last four characters, as a channel key's `hint`, so a person
    /// can see which key is saved. Left out for a key under eight characters,
    /// where four would be half of it. Never the key itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_hint: Option<String>,
    pub label: String,
    /// What an `hls://` output of a show without compositing was given, as
    /// `show.output.set` takes it, less the viewer key. Read while it runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<HlsOutputParams>,
    /// What the plan gave it, while its stream is live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<DestinationPlan>,
    /// A platform id from the table: youtube, facebook, twitch, custom, srt,
    /// or the two that stay on this machine, file and hls.
    pub platform: String,
    /// Where a player opens it, for an output this machine serves as HLS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playback: Option<Playback>,
    /// Connections lost and made again since it was switched on.
    pub reconnects: u32,
    /// Why it is not sending what it asked for, and what would fit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<DestinationRefusal>,
    /// What it asked to be converted to. Absent: sent as it arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    /// The server as it was given, without its query or a user and password,
    /// for an edit form to show. Only for a destination whose key is kept
    /// apart from the address; left out where the key may be the address's
    /// own path, as on a whole address pasted with no key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    /// Milliseconds since `state` last changed.
    pub since_ms: u64,
    pub state: DestinationState,
    /// Which of the channel's streams to send. `*` is the first live one.
    pub stream: String,
    /// The scheme, host and port, and nothing that could carry a key.
    pub uri_host: String,
    /// For a channel's watch link: the ways its address offers viewers and
    /// the numbers LL-HLS runs on. Change them with `channel.destination.set`
    /// `ways` and `part_ms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watch: Option<WatchWays>,
}

/// Copied as it arrives, or converted.
pub type DestinationMode = String;
/// The values api_level 1 knows for [`DestinationMode`].
pub const DESTINATION_MODE_VALUES: &[&str] = &["copy", "transcode"];

/// The plan's answer for one destination.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DestinationPlan {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioShape>,
    /// The video encoder, `h264-videotoolbox`, and why that one. Absent for a
    /// copy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder_reason: Option<String>,
    pub mode: DestinationMode,
    /// The plan's nodes this destination reads, so a page can show which
    /// work it shares with the channel's other destinations.
    pub nodes: Vec<String>,
    /// One sentence: "copied: the source's video goes out as it is", "encoded
    /// because the source is 1920x1080 and this output wants 1280x720".
    pub reason: String,
    /// The stream it was planned against, when the destination names `*`.
    pub stream: String,
    /// What goes out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoShape>,
}

/// Why a destination that asked for a rendition is not sending, and what
/// would. `error` on the destination carries the same sentence.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DestinationRefusal {
    /// Renditions that would fit now, largest first.
    pub advice: Vec<RenditionAdvice>,
    /// `governor` (the machine has no room), `plan` (nothing here can make
    /// it), `shed` (it ran and was stopped to keep what is on air).
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub have: Option<Cost>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need: Option<Cost>,
}

/// Where a destination has got to.
pub type DestinationState = String;
/// The values api_level 1 knows for [`DestinationState`].
pub const DESTINATION_STATE_VALUES: &[&str] = &["off", "waiting", "connecting", "live", "reconnecting", "failed"];

/// `channel.destination.to_output`. Send the programme where a channel's
/// destination points, with its key and format, without the key ever
/// leaving the core.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DestinationToOutputRequest {
    /// The destination's id within the channel.
    pub destination: String,
    /// The channel.
    pub id: String,
    /// Whether to take the destination off the channel once the output is
    /// added, so an encoder sent to the channel later cannot use the same
    /// key at the same time. On unless said otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove: Option<bool>,
    /// Under a station, the show that sends it. Left out, the show the
    /// connection is on, or the first show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Detected {
    /// What was found: the command's path, or the config folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
    pub installed: bool,
    pub name: String,
    pub tool: AgentTool,
}

/// What an imported `transcoder deviceid=N` does.
pub type DeviceIdMode = String;
/// The values api_level 1 knows for [`DeviceIdMode`].
pub const DEVICE_ID_MODE_VALUES: &[&str] = &["spread", "file"];

/// One device token, without its secret.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceToken {
    /// When it was made, RFC 3339 in UTC.
    pub created: String,
    /// Recorded against every take in `program.history`, like any token id.
    pub id: String,
    pub label: String,
    pub scope: Scope,
}

/// Use of one hardware device by a plan.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceTotal {
    pub millis: u32,
    pub sessions: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceUse {
    pub id: String,
    /// `videotoolbox`, `nvidia`, `va`.
    pub kind: String,
    pub room_millis: u32,
    /// Absent when the device showed no limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sessions_max: Option<u32>,
    pub sessions_used: u32,
    pub used_millis: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscoverAnswer {
    pub found: Vec<Found>,
}

/// `device.discover`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscoverRequest {
    /// How long to look, shared between the devices. Two seconds by default,
    /// four and a half at most, because no method blocks for five.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscoverRequest2 {
    /// How long to listen. Capped at 4.5 seconds, so the call stays inside the
    /// five second ceiling every method is held to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}

/// `scene.edit.begin`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DraftRecord {
    /// The document's revision when the draft was taken. An apply is refused
    /// when the scene has changed since.
    pub base_seq: u64,
    /// Pass this as `draft` on any `scene.item.*` call to edit the copy.
    pub draft: String,
    /// True when the client asked to edit on air.
    pub live: bool,
    /// The client that opened it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The scene it was taken from.
    pub scene: String,
    /// The scene as it stands, so the client has something to draw at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<SceneView>,
}

/// `scene.edit.apply` and `discard`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DraftRequest {
    pub draft: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DuplicateSceneRequest {
    /// What to call the copy. A name already in use gets a number after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub scene: String,
}

/// `source.duplicate`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DuplicateSourceRequest {
    /// The source to copy.
    pub id: String,
    /// Name for the copy. The original's name and " copy" when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Id for the copy. Derived from its name when omitted, with a numeric
    /// suffix if that is taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_id: Option<String>,
}

/// `scene.edit.begin`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditBeginRequest {
    /// True to edit the scene that is on air as you go. The default is off
    /// air: the draft is applied on the next take or on an explicit apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    pub scene: String,
}

/// Where a rendition's picture is encoded, when it must be one or the other.
pub type EncoderPick = String;
/// The values api_level 1 knows for [`EncoderPick`].
pub const ENCODER_PICK_VALUES: &[&str] = &["gpu", "cpu"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnrolRequest {
    /// Where the node is, for the record. The node always dials the core, so
    /// this is what `node.list` shows before it has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// What the node will call itself. A slug: it goes in `place` and in the
    /// node's certificate.
    pub name: String,
    /// How long the token is good for. Default one hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_secs: Option<u64>,
}

/// One thing a client can offer as a button. `label` is the button's text,
/// `kind` says what pressing it does, and the other fields are the ones that
/// kind uses. Flat rather than an enum with data, so every generated client
/// reads every field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ErrorAction {
    /// `retry`: how long to wait first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_ms: Option<u64>,
    /// `set-config`: what `config.get` says about the key: `live`,
    /// `next_source` or `restart`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applies: Option<String>,
    /// A command the person runs themselves, for what only the operating
    /// system can supply. A client shows it with a copy button, beside the
    /// action's own button when the kind is not `copy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// `open`: a dialog, such as `settings`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialog: Option<String>,
    /// `set-config`: the dotted key. `open`: the setting to show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub kind: ActionKind,
    /// Short, in the imperative, for a person: "Turn the multiview on".
    pub label: String,
    /// `install-plugin` and `enable-plugin`: the plugin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `open`: a panel by id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panel: Option<String>,
    /// `setup`: the piece to set up, `web` or a plugin's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece: Option<String>,
    /// `set-config`: the value to send.
    pub value: Value,
}

/// `replay.event.delete`, and anything else that names one event.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventIdRequest {
    pub id: String,
}

/// `replay.event.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventList {
    pub events: Vec<ReplayEvent>,
}

/// `replay.event.rename`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventRenameRequest {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportRequest {
    /// Put the clips themselves in, as base64, rather than their names and
    /// sizes. Refused past 256 MB: copy the media folder instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_media: Option<bool>,
    /// Put stream keys, channel keys, destination addresses and the control
    /// token in the file. Off unless asked; admin scope either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_secrets: Option<bool>,
    /// What to call the project. Defaults to "GodwinMix project".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whatever the page wants back when the file is opened: its layout and
    /// its settings. Carried as it is.
    pub page: Value,
}

/// `scene.export`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportRequest2 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    /// `json` for the document alone, `zip` for a bundle with its assets, or
    /// `dir` for the same bundle unpacked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Where to write it, on the machine the mixer is running on. Required for
    /// `dir`. For `zip`, leaving it out hands the bytes back as base64.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// The `ext` table from 03 section 6.
///
/// Every key is off by default. A terminal UI takes meters and tally and
/// declines multiview; a Stream Deck takes tally only; an agent takes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ext {
    /// `event/agent.state` when a threshold crosses or a state flips, with a
    /// snapshot URL. `true` takes the defaults from 09 section 5 item 12.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentExt>,
    /// `event/meters` at 10 per second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meters: Option<bool>,
    /// The mosaic: binary frames and `event/multiview.layout`. `false` or
    /// omitted builds nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiview: Option<MultiviewExt>,
    /// `event/source.position` for seekable sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub positions: Option<bool>,
    /// The preview scene, composited in the multiview pipeline at mosaic size,
    /// or `"full"` for a full resolution preview compositor built while
    /// subscribed. See 11 section 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<PreviewExt>,
    /// The programme itself at full quality, for a full screen output on a
    /// projector or a second monitor: one JPEG per programme frame, at up to
    /// the canvas's size, off the raw programme tee while subscribed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub programme: Option<ProgrammeExt>,
    /// `event/tally`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tally: Option<bool>,
    /// `event/telemetry`: a line of numbers per tick, at 1 to 10 per second.
    /// This is what turns the probes on; nothing measures until it is here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub telemetry: Option<TelemetryExt>,
    /// Anything this build does not know a name for.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// `feed.add`: the fields of [`FeedSpec`], with anything else refused.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedAddRequest {
    /// `http://`, `https://`, `ws://` or `wss://`. Nothing else is fetched.
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<FeedFormat>,
    /// Sent with every request, for an API key. Sealed once stored.
    pub headers: BTreeMap<String, Value>,
    /// A slug: lower case letters, digits and dashes. Never changes.
    pub id: String,
    /// Seconds between fetches of a polled feed. At least 5; 30 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// Seconds one fetch may take. 10 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<f64>,
}

/// How the body is read. `auto` decides from the content type and the first
/// byte; `sse` reads an `http(s)` address as a Server-Sent Events stream.
pub type FeedFormat = String;
/// The values api_level 1 knows for [`FeedFormat`].
pub const FEED_FORMAT_VALUES: &[&str] = &["rss", "csv", "text", "sse", "auto", "json"];

/// `feed.remove` and `feed.binding.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedIdRequest {
    pub id: String,
}

/// Which of the three a channel has.
pub type FeedKind = String;
/// The values api_level 1 knows for [`FeedKind`].
pub const FEED_KIND_VALUES: &[&str] = &["programme", "encoder", "pull"];

/// `feed.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedList {
    pub bindings: Vec<BindingStatus>,
    pub feeds: Vec<FeedStatus>,
}

/// The three ways a channel is fed, as `channel.add` and `channel.set`
/// take them: `{"kind": "programme"}`, `{"kind": "encoder"}` or
/// `{"kind": "pull", "url": "rtmp://..."}`.
pub type FeedRequest = Value;

/// `feed.set`: only what is named changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<FeedFormat>,
    /// Replaces the headers. A value of `"__secret__"` keeps what is stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, Value>>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<f64>,
}

/// How the feed is doing.
pub type FeedState = String;
/// The values api_level 1 knows for [`FeedState`].
pub const FEED_STATE_VALUES: &[&str] = &["live", "waiting", "connecting", "reconnecting", "off"];

/// Where a feed is.
pub type FeedState2 = String;
/// The values api_level 1 knows for [`FeedState2`].
pub const FEED_STATE2_VALUES: &[&str] = &["starting", "ok", "failing", "paused"];

/// A feed with what it has been doing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedStatus {
    /// `http://`, `https://`, `ws://` or `wss://`. Nothing else is fetched.
    pub address: String,
    /// Size of the last body read, in bytes.
    pub bytes: u64,
    /// Attempts in a row that failed.
    pub failures: u32,
    /// Fetches or messages read since the core started.
    pub fetches: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<FeedFormat>,
    /// Sent with every request, for an API key. Sealed once stored: read
    /// back as `"__secret__"`, and `"__secret__"` written back keeps it.
    pub headers: BTreeMap<String, Value>,
    /// A slug: lower case letters, digits and dashes. Never changes.
    pub id: String,
    /// Seconds between fetches of a polled feed. At least 5; 30 when absent.
    /// Not used by a websocket or an event stream, which push.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_s: Option<f64>,
    /// `polled`, `websocket` or `sse`.
    pub kind: String,
    /// When what was read last differed from what came before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// When something was last read, RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_fetch: Option<String>,
    /// Fetches the server answered `304 Not Modified`.
    pub not_modified: u64,
    /// Stopped by `feed.pause`: nothing is fetched and nothing is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    pub state: FeedState2,
    /// Seconds one fetch may take before it counts as failed. 10 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<f64>,
}

/// `feed.test`: fetch once and show what a selection picks.
///
/// Give `id` for a feed that exists, or `address` (with `format`, `headers`
/// and `timeout_s` if it needs them) for one that does not yet. Nothing is
/// stored and nothing is written.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedTestRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<FeedFormat>,
    /// Fetch again even when the feed has a document already.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fresh: Option<bool>,
    pub headers: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// A path to try. See [`BindingSpec`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<f64>,
}

/// What `feed.test` found.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedTestResult {
    pub bytes: u64,
    /// The format it was read as.
    pub format: FeedFormat,
    /// The keys at the top of the document.
    pub keys: Vec<String>,
    /// Every path in the document down to a few levels, with `[]` for a
    /// list, each with an example value: the paths `select` takes.
    pub paths: Vec<PathExample>,
    /// The document, with long lists cut to their first few elements and
    /// long strings shortened, for a person or an agent to read paths from.
    pub preview: Value,
    /// What `select` picked, when one was given.
    pub selected: Value,
    pub took_ms: u64,
    /// What a binding with this selection would write.
    pub value: Value,
}

/// What a field holds.
pub type FieldType = String;
/// The values api_level 1 knows for [`FieldType`].
pub const FIELD_TYPE_VALUES: &[&str] = &["text", "color", "image"];

/// One field and what it shows now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FieldValue {
    /// What it shows when the source's params do not say. For `accent`,
    /// `text` and `panel` the station's brand colours come before this.
    pub default: String,
    /// The width, in the template's own units, a text holding this field is
    /// shrunk to fit inside. Absent for a field that is never shrunk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<f64>,
    /// What a form calls it.
    pub label: String,
    /// The name in `{{name}}` and in `params.fields`: lower case letters,
    /// digits and underscores.
    pub name: String,
    /// Whether the source's params set it, rather than a default.
    pub set: bool,
    #[serde(rename = "type")]
    pub r#type: FieldType,
    /// What is on screen: the source's own value, the brand colour or the
    /// default, in that order.
    pub value: String,
}

/// One file a setup writes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileWrite {
    pub action: Action,
    /// Where the file was copied before it was changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    pub path: String,
    /// In words: "the godwinmix MCP server", "the godwinmix-design skill".
    pub what: String,
}

/// One filter in an item's chain.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub params: Value,
    /// The plugin qualified provide id, for example `chroma/filter`.
    #[serde(rename = "type")]
    pub r#type: String,
}

/// `filter.remove`, and anything else that names one filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterIdRequest {
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterListing {
    pub filters: Vec<FilterRecord>,
}

/// One filter as the core reports it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterRecord {
    pub id: String,
    /// The settings in force, as `filter.set` last left them.
    pub params: BTreeMap<String, Value>,
    pub side: String,
    /// Absent on a programme filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(rename = "type")]
    pub r#type: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterRemoved {
    pub removed: String,
}

/// A source filter that had to be copied onto each placement.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterReport {
    pub filter: String,
    pub obs_type: String,
    /// The items it was copied onto, by their path in the document.
    pub placements: Vec<String>,
    pub source: String,
}

/// One thing the validator found.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Finding {
    /// A stable machine readable code, so a client can filter or translate.
    pub code: String,
    /// The numbers behind the message, for a client that draws them.
    pub detail: Value,
    /// The items involved, in the order the message names them.
    pub items: Vec<Id>,
    /// One sentence naming the state and the next step.
    pub message: String,
    /// The scene it is in, when it is about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<Id>,
    pub severity: Severity,
}

/// How a picture goes into a size of another shape.
pub type Fit = String;
/// The values api_level 1 knows for [`Fit`].
pub const FIT_VALUES: &[&str] = &["pad", "crop", "stretch"];

/// How content fills its frame. SVG's vocabulary, which replaces OBS's seven
/// bounds types and maps onto `sizing-policy` on a `glvideomixer` pad.
pub type Fit2 = String;
/// The values api_level 1 knows for [`Fit2`].
pub const FIT2_VALUES: &[&str] = &["none", "contain", "cover", "stretch", "fit-width", "fit-height", "max"];

/// Content on the wire. The same four shapes as the tree, except that a group
/// names no children: they are records whose parent is the group.
pub type FlatContent = Value;

/// `event/flush`: the end of a batch. A client renders here and not before.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Flush {
    /// The sequence number of the last event in the batch.
    pub seq: u64,
}

/// One thing found on the network.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Found {
    /// `host:port`, ready to hand to `godwinmix node --core`.
    pub address: String,
    /// The bridge version it speaks.
    pub api: u32,
    /// The instance name, which is the node's name.
    pub name: String,
    /// `node` or `core`.
    pub role: String,
}

/// A frame rate as a fraction, so 29.97 is exact.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fps {
    pub den: u32,
    pub num: u32,
}

/// The rectangle an item is fitted into.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frame {
    pub h: f64,
    pub w: f64,
}

/// `fx.assign`: the transition a take uses when it names none.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxAssignRequest {
    /// The scene this is for. Absent sets the default for every take.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// Any name `program.transitions` lists: a built in one such as `fade`,
    /// or an fx item such as `light-leak`. Absent or null clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
}

/// What `fx.assign` keeps, in the library's `assign.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxAssignments {
    /// Used by a take that names no transition, when its scene has none of
    /// its own. `cut` is still a cut whatever this says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// By scene name.
    pub scenes: BTreeMap<String, Value>,
}

/// How a clip is put over the picture.
pub type FxBlend = String;
/// The values api_level 1 knows for [`FxBlend`].
pub const FX_BLEND_VALUES: &[&str] = &["normal", "screen", "add", "luma"];

/// One item in `fx.list`: the manifest, and what this machine makes of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blend: Option<FxBlend>,
    /// How much of the picture the clip covers at that frame, 0 to 1. Under
    /// about 0.9 the cut may show; the import says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<f64>,
    /// The frame the import found most covered, which is where the cut goes
    /// unless `cut_at_ms` says otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_at_measured_ms: Option<u64>,
    /// When the scenes swap under a clip, in milliseconds from its start.
    /// Absent is `cut_at_measured_ms`, then half way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_at_ms: Option<u64>,
    /// The folder on the mixer's machine.
    pub dir: String,
    /// How long it runs. A clip's own length; a matte or a shader's default,
    /// which a take may override with `duration_ms`.
    pub duration_ms: u64,
    /// Whether `fx.fire` may play it over the programme on its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<bool>,
    /// The media file, inside the folder: a clip, a picture or a `.glsl`.
    pub file: String,
    /// A matte read white first instead of black first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invert: Option<bool>,
    pub kind: FxKind,
    /// Where it came from and on what terms, as the pack said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// The slug every method and a take names it by, such as `light-leak`.
    pub name: String,
    /// Anything an operator should know, in a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `starter` (shipped with the mixer, read only) or `library`.
    pub origin: String,
    /// A moving preview: a strip of frames in one JPEG, see `fx.preview`.
    pub preview: String,
    /// `cpu`, `gpu`, or `fade` for a shader this machine can only run as a
    /// dissolve. Absent for a clip or a matte, which always run on the CPU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs: Option<String>,
    /// A matte's soft edge, 0 (hard) to 1. 0.1 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub softness: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// What a picker shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Whether a take may use it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<bool>,
}

/// `fx.fire`: play an effect over the programme once.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxFireRequest {
    /// A blend for this firing only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blend: Option<FxBlend>,
    pub name: String,
    /// How strong, 0 to 1. 1 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
}

/// What `fx.fire` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxFired {
    /// How long it will be on the programme.
    pub duration_ms: u64,
    pub name: String,
}

/// `fx.import`: a file, a folder or a zip on the mixer's machine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxImportRequest {
    /// How a clip is put over the picture, when the import should not decide.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blend: Option<FxBlend>,
    /// Where the scenes swap, when the measured frame is not the one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_at_ms: Option<u64>,
    /// What it is, when the import should not decide by looking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<FxKind>,
    /// The slug to give it. Taken from the file name when absent. Ignored for
    /// a folder or a zip, whose items are named after their files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// An absolute path, or a name in the media library (where `media.upload`
    /// puts a file). A folder or a zip imports everything in it it can read.
    pub path: String,
    /// Write over an item of the same name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
}

/// What `fx.import` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxImported {
    pub imported: Vec<FxEntry>,
    /// Files that were not imported, each with why.
    pub skipped: Vec<FxSkipped>,
}

/// What a file is, which decides how it is drawn.
pub type FxKind = String;
/// The values api_level 1 knows for [`FxKind`].
pub const FX_KIND_VALUES: &[&str] = &["stinger", "overlay", "matte", "shader"];

/// What `fx.list` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxList {
    /// The transition a take uses when it names none, overall and by scene.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned: Option<FxAssignments>,
    /// Item folders that would not read, each with the reason.
    pub errors: Vec<String>,
    pub fx: Vec<FxEntry>,
    /// Whether GStreamer GL runs here, which decides `runs` for a shader.
    pub gpu: bool,
}

/// `fx.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxListRequest {
    /// `transition` or `effect` to see only those. Absent lists all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// `fx.get`, `fx.remove` and `fx.preview`: one item by name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxNameRequest {
    pub name: String,
}

/// What `fx.preview` answers: a strip of frames side by side in one JPEG.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxPreview {
    /// How long the strip takes to play once, in milliseconds.
    pub duration_ms: u64,
    pub frame_height: u32,
    pub frame_width: u32,
    pub frames: u32,
    pub name: String,
    /// `GET` this for the JPEG.
    pub url: String,
}

/// `fx.set`: change what an item does. Only what is named moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blend: Option<FxBlend>,
    /// Where the scenes swap. 0 puts it back to the measured frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_at_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invert: Option<bool>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub softness: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxSkipped {
    pub file: String,
    pub reason: String,
}

/// What `plugin.gallery` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gallery {
    /// The marketplaces read, and how fresh each copy is.
    pub marketplaces: Vec<GalleryMarketplace>,
    /// True when a marketplace was due and could not be reached, so what is
    /// shown is the copy from before.
    pub offline: bool,
    /// This machine, as a platform triple: `windows-x86_64`.
    pub platform: String,
    /// Every plugin listed, once each, highest tier first.
    pub plugins: Vec<GalleryEntry>,
}

/// `gallery.duplicate`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryDuplicateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The copy's name. Default: the name with "copy" after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// `gallery.edit`: change what is said about an item, or its field values.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryEditRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub tags: Value,
    /// Field values to keep with the item; `null` drops one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

/// One plugin, as a gallery card and its detail view show it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// It ships with GodwinMix and installs with no download.
    pub bundled: bool,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub downloads: Option<u64>,
    /// The index put it in the Featured row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured: Option<bool>,
    /// The card's word for that: "Runs here", "Not for Windows".
    pub fit: String,
    /// The sentence behind it.
    pub fit_detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    /// Picture URLs, loaded by the browser from where they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// What to pass to `plugin.add` as `source`.
    pub install: String,
    pub installed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_version: Option<String>,
    pub kinds: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    pub marketplace: String,
    /// Every picture and clip for the detail view's carousel, in order, each
    /// with its type. Made from `screenshots` when the index has no `media`.
    pub media: Vec<GalleryMedia>,
    pub name: String,
    /// The first animation or video, which a card plays on hover. Empty when
    /// there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// Whether it runs on this machine at this mixer's protocol level.
    pub runs_here: bool,
    pub screenshots: Vec<String>,
    /// Whether that version's assets were signed by the marketplace's CI.
    pub signed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stars: Option<u64>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// custom, bronze, silver or gold.
    pub tier: String,
    /// The human name. The name when the listing has none.
    pub title: String,
    /// Installed, and the listing has a newer version.
    pub update: bool,
    /// When it last changed, RFC 3339.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    /// The newest listed version this mixer can run, else the newest listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Every version listed, oldest first.
    pub versions: Vec<String>,
}

/// `gallery.export`: items as one zip to carry to another mixer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryExportRequest {
    /// The ids, as a list or one string with commas. Default: every item
    /// that was not shipped with the mixer.
    pub ids: Value,
    /// Where to write the zip on the mixer. Default: the gallery's
    /// `exports` folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// The answer to `gallery.export`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryExported {
    pub ids: Vec<String>,
    pub path: String,
    pub size_bytes: u64,
    /// Where a browser downloads it from this mixer.
    pub url: String,
}

/// One item by id: `gallery.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryIdRequest {
    /// The item's id from `gallery.list`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// `gallery.import`: files made elsewhere, checked one by one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryImportRequest {
    /// The same as base64, with `filename`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// A file or a folder on the mixer: a gallery zip, an SVG, an HTML page
    /// or a folder or zip with one, an OGraf package, a PNG or WebP, a WebM
    /// or MOV. A folder of several of these imports each.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Write over items with the same id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
}

/// The answer to `gallery.import`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryImported {
    pub added: Vec<GalleryItem>,
    pub refused: Vec<Refused>,
}

/// One item, as `gallery.list` describes it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The fields a template or OGraf graphic has, with their defaults.
    pub fields: Vec<TemplateField>,
    /// The slug every other gallery method takes: `storm-lower-third`.
    pub id: String,
    pub kind: GalleryKind,
    /// Who or what saved it, in its own words: `claude-code`, `opencode`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made_by: Option<String>,
    /// Whether it moves by itself: a clip, a page, a ticker.
    pub moves: bool,
    /// A file of the item a page plays as its moving preview, served at
    /// `/api/v1/gallery/{id}/files/{moving}`: a clip itself, or the item's
    /// own `preview.webm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moving: Option<String>,
    pub name: String,
    pub origin: Origin,
    /// The sources on this mixer drawing it now.
    pub placed: Vec<String>,
    /// When it was saved, as RFC 3339, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved: Option<String>,
    pub tags: Vec<String>,
    /// Whether the picture under it shows through anywhere.
    pub transparent: bool,
    /// The address `source.add` takes for it, when it is one source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// The values this item fills its fields with, over the defaults.
    pub values: BTreeMap<String, Value>,
    pub zone: Zone,
}

/// What an item is, which decides how it is drawn and how it is added.
pub type GalleryKind = String;
/// The values api_level 1 knows for [`GalleryKind`].
pub const GALLERY_KIND_VALUES: &[&str] = &["template", "image", "clip", "html", "ograf", "ticker", "text", "set", "transition", "effect"];

/// The answer to `gallery.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryList {
    /// The folder saved items live in, on the mixer.
    pub dir: String,
    /// Folders that look like items and would not read, and why.
    pub errors: Vec<String>,
    pub items: Vec<GalleryItem>,
    /// How many items match before `limit` cut the list.
    pub total: i64,
}

/// `gallery.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryListRequest {
    /// Only this kind: template, image, clip, html, ograf, ticker, text, set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// At most this many. Default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Words to look for in the name, tags, description and kind:
    /// `"lower third"`, `"red news"`, `"background"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}

/// One marketplace the gallery read.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryMarketplace {
    /// When the copy was fetched, seconds since the epoch. 0 when there is none.
    pub fetched: u64,
    pub name: String,
    /// Why it was not fetched just now, when it was due.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// What was added: `owner/repo`, a URL or a path.
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// One picture or clip in a plugin's gallery.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryMedia {
    /// `image`, `animation` (a GIF or an animated WebP) or `video`.
    #[serde(rename = "type")]
    pub r#type: String,
    pub url: String,
}

/// `gallery.place`: add an item to a scene in its zone. Hidden unless
/// `visible`; `gallery.show` takes it on air.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryPlaceRequest {
    /// For a set: the camera source standing in it. Default: the source on
    /// air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The scene to add it to. Default: the scene on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// For a set: what the camera stands in front of, "green", "blue" or
    /// "none" (the person cut out with no screen). Default: what the set
    /// says, else read off the camera's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    /// Field values for this placement, over the item's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, Value>>,
    /// Show it at once. Default false: placed hidden, ready to take.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    /// Where on the canvas, over the item's own zone: full, lower-third,
    /// bug, top, bottom, center, overlay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

/// The answer to `gallery.place`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryPlaced {
    pub id: String,
    /// The scene item's name, for `gallery.show` and `scene.item.set`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// True for a set, which becomes a scene of its own.
    pub new_scene: bool,
    pub next: String,
    pub scene: String,
    /// The source drawing it. For a set, the scene's sources are in `scene`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// True when it was on the scene already, and only its values changed.
    pub updated: bool,
    pub visible: bool,
}

/// The answer to `gallery.preview`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryPreview {
    /// One line about the picture, for a model reading it.
    pub caption: String,
    pub encoding: String,
    pub format: String,
    /// How it was made: `drawn` by the mixer now, `poster` (the item's own
    /// preview file), `source` (a frame of a source drawing it), or `card`
    /// (a placeholder naming the kind, when nothing could draw it here).
    pub from: String,
    pub height: u32,
    pub id: String,
    /// The JPEG, base64.
    pub image: String,
    pub width: u32,
}

/// `gallery.preview`: a picture of an item, drawn on demand.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryPreviewRequest {
    /// What shows through the transparent parts: `checker` (the default),
    /// `black`, `white`, or a colour `#rrggbb`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Field values to try, over the item's own, without saving them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, Value>>,
    /// Pixels wide, 64 to 1920. Default 960, which is what reading a lower
    /// third needs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `plugin.gallery`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryRequest {
    /// Fetch every marketplace now, however fresh its copy. Without it a copy
    /// younger than ten minutes is read as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh: Option<bool>,
}

/// `gallery.save`: one call for any kind. Give exactly one of `svg`, `html`,
/// `data`, `file`, `source` or `set`; the kind is worked out from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GallerySaveRequest {
    /// A picture or a clip as base64, or as a `data:` URI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A file or a folder on the mixer's machine: an SVG, a picture, a clip,
    /// an HTML page or a folder holding one, an OGraf package, a zip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The name `data` had, for its type: `logo.png`, `sting.webm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// More files an HTML page loads, by name: text, or a `data:` URI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<BTreeMap<String, Value>>,
    /// A whole HTML page, with its CSS and script inline. Transparent where
    /// the page has no background.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// template, image, clip, html, ograf, ticker, text or set. Usually left
    /// out: it is worked out from what you give.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Who made it, in a word: `claude-code`, `opencode`, `pi`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made_by: Option<String>,
    /// Say it moves, or does not, when the gallery would guess wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moves: Option<bool>,
    /// What people call it: `"Storm warning lower third"`. The id is made
    /// from it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Write over an item with the same id. Every source drawing it is drawn
    /// again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
    /// A virtual set: `{"background": ..., "foreground": ..., "settings":
    /// {...}}`. Each picture is a gallery id, a media file, a path or a
    /// `data:` URI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<SetSpec>,
    /// A ticker or text source as `source.add` takes it: `{"uri":
    /// "ticker:", "params": {...}}`.
    pub source: Value,
    /// A whole SVG document. With `{{fields}}` in it, it is a template;
    /// without, a picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg: Option<String>,
    /// Words to find it by: `["news", "red"]`, or `"news, red"`.
    pub tags: Value,
    /// Say it has transparency, or not, when the gallery would guess wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transparent: Option<bool>,
    /// What to fill a template's fields with, by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<BTreeMap<String, Value>>,
    /// Where it goes when placed: full (a background), lower-third, bug,
    /// top, bottom, center, overlay. Worked out when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

/// The answer to `gallery.save`, `gallery.edit` and `gallery.duplicate`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GallerySaved {
    pub item: GalleryItem,
    /// What to call next.
    pub next: String,
    /// The folder it was written to.
    pub path: String,
    /// Sources drawing it that were drawn again.
    pub redrawn: Vec<String>,
    /// Things that did not stop the save and are worth fixing.
    pub warnings: Vec<String>,
}

/// `gallery.show`: take a placed item on air, or off.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryShowRequest {
    /// The gallery id, the source id or the scene item's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Default: the scene on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// True to show, false to hide. Default true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
}

/// The answer to `gallery.show`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GalleryShown {
    pub item: String,
    pub scene: String,
    /// For a set: the scene was taken to the programme rather than an item
    /// shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub took: Option<bool>,
    pub visible: bool,
}

/// One item's derived box.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geometry {
    pub height: f64,
    pub item: Id,
    /// The item's own opacity multiplied by every group's above it.
    pub opacity: f64,
    /// The names from the top item down, so a message can say
    /// `corner / pulpit` rather than an id.
    pub path: String,
    /// Present for an item whose content is a source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub source_height: f64,
    /// The canvas, which is what the document knows about a source's own size
    /// until the mixer says otherwise. Named so a client that does know can
    /// tell the two apart.
    pub source_width: f64,
    pub width: f64,
    pub x: f64,
    pub y: f64,
}

/// `program.golive`: add the page, add the destination, take the page.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GoLiveRequest {
    /// Source id. Derived from the host when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Where to send the programme. Added as an output unless one already
    /// sends there. Omit to leave the outputs alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtmp: Option<String>,
    /// "auto" (the default) or "off". See `source.add`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superimpose: Option<String>,
    /// The page to put on air. Plain http(s); `web+` is added here.
    pub url: String,
}

/// What `program.golive` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GoLiveResult {
    /// The output that was created or reused, if one was asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// The source that was created or reused.
    pub source: String,
    /// Where the source is now. It goes to programme as soon as it is live.
    pub state: SourceState,
}

/// `governor.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GovernorStatus {
    /// Unix seconds of the calibration in use; absent before the first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibrated_at: Option<u64>,
    /// True while a calibration is running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibrating: Option<bool>,
    pub cpu: CpuUse,
    pub devices: Vec<DeviceUse>,
    pub egress_kbps: u32,
    /// The key the calibration is stored under.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// What arrives: every channel stream and every direct show's input,
    /// as last counted. Zero on a core with no station.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ingress_kbps: Option<u32>,
    pub shed: Vec<ShedNote>,
}

/// One GPU: what it is, its newest reading and the ones before it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuDevice {
    /// The shows and channels whose conversion runs on this card, by id.
    /// Filled by a station; empty from a core on its own.
    pub channels: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    /// One a second, oldest first, the last two minutes at most.
    pub history: Vec<GpuSample>,
    pub index: u32,
    /// `NVIDIA GeForce RTX 3060`.
    pub name: String,
    pub now: GpuSample,
}

/// One show or channel `gpu.rebalance` placed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuMove {
    /// The card it was on, if it was on one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<u32>,
    pub id: String,
    pub to: u32,
}

/// Which NVIDIA GPU a rendition's decode, scale and encode run on: a CUDA
/// device index (0 is the first card), or `"auto"`, the card with the least
/// work when the channel starts. All three steps stay on that one card, so
/// a picture never crosses from one card's memory to another's.
pub type GpuPick = Value;

/// `gpu.rebalance`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuRebalance {
    pub dry_run: bool,
    /// The cards placed on, by CUDA device index.
    pub gpus: Vec<u32>,
    /// How many were placed and stay where they are.
    pub kept: u32,
    /// Each one whose card changes, or would. A move restarts its encode,
    /// so its HLS output starts a new segment.
    pub moved: Vec<GpuMove>,
}

/// `gpu.rebalance`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuRebalanceRequest {
    /// True: answer where each would go, and move nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Only these shows or channels, by id. Left out: every one placed by
    /// `auto`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<String>>,
}

/// One reading of one GPU. A number the driver would not give is left out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuSample {
    /// Unix milliseconds.
    pub at_ms: u64,
    /// NVDEC, percent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decoder_pct: Option<u32>,
    /// The sessions' average frame rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder_fps: Option<u32>,
    /// NVENC, percent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder_pct: Option<u32>,
    /// Open NVENC sessions, every process on the machine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder_sessions: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fan_pct: Option<u32>,
    /// The 3D and compute engines, percent of the last sample period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_pct: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphics_mhz: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_mhz: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_total_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_used_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_limit_w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_c: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_mhz: Option<u32>,
}

/// `gpu.status`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuStatus {
    /// How often a reading is taken while someone asks.
    pub every_ms: u32,
    pub gpus: Vec<GpuDevice>,
    /// Why there are no GPUs, or what is missing, in one sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `nvml`, `nvidia-smi`, or `none`.
    pub source: String,
}

/// `gpu.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GpuStatusRequest {
    /// Only the history after this time, unix milliseconds: what a client
    /// that already holds the rest asks for. Left out, the whole history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since_ms: Option<u64>,
}

/// The one word [`GpuPick`] takes.
pub type GpuWord = String;
/// The values api_level 1 knows for [`GpuWord`].
pub const GPU_WORD_VALUES: &[&str] = &["auto"];

/// `scene.graphic.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphicListing {
    pub graphics: Vec<GraphicType>,
}

/// One graphic this core can place, as the catalogue has it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphicType {
    /// The `[provides.designer]` block, when the plugin wrote one: the icon
    /// for the add gallery, the UI schema, the default frame and the gizmos.
    pub designer: Value,
    /// The OGraf manifest's path inside the plugin, so a client can fetch it.
    pub manifest: String,
    pub ograf: Ograf,
    pub plugin: String,
    pub provide: String,
    /// The plugin qualified id an item's `content.graphic` names,
    /// `ograf/lower-third`.
    pub type_id: String,
}

/// `source.group`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroupSourcesRequest {
    /// The tray folder to put them in. Null takes them out of the one they
    /// are in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub sources: Vec<String>,
}

/// What `guest.invite.list` answers, and the payload of `event/guest.changed`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GuestList {
    pub guests: Vec<Invite>,
    /// The most guests this show takes at once.
    pub max_guests: i64,
    pub talkback: TalkbackState,
}

/// Where a guest is.
pub type GuestState = String;
/// The values api_level 1 knows for [`GuestState`].
pub const GUEST_STATE_VALUES: &[&str] = &["invited", "joining", "live", "gone"];

/// One channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendChannel {
    /// The conversion, when `profile` is `custom`. A Flussonic `transcoder`
    /// line is imported as one of these.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<TranscodeProfile>,
    /// False: kept, and its show stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The NVIDIA GPU its conversion runs on, a CUDA device index (0 is the
    /// first card). Left out: placed on the card with the least work when
    /// it starts, and kept there while it runs. A Flussonic `deviceid` is
    /// read into it when the import takes the file's numbers as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hls: Option<ChannelHls>,
    pub input: ChannelInput,
    /// The channel's public name: letters, digits, `-`, `_` and `.`, up to
    /// 64. It is the path every player and gateway uses,
    /// `/<name>/index.m3u8`, so it never changes once viewers have it. The
    /// show's id is made from it.
    pub name: String,
    /// Where it came from: `added here`, `import of <source>`, or
    /// `<file>, edited here`. Set by the station; ignored when sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    pub outputs: Vec<ChannelOutput>,
    /// A profile's id from `headend.channel.list` (`copy` passes the input
    /// through as it comes), or `custom` with `custom` set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// What the screen and the show list call it. Left out: the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// This channel's own picture settings, over its profile's: each field
    /// set here replaces the profile's on every rendition, and the rest
    /// come from the profile. For what one channel needs and its profile
    /// should not say: `aspect` for a broadcaster that flags its picture
    /// wrong, `deinterlace`, `fit`. Left out: the profile as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_overrides: Option<VideoWant>,
}

/// An encoder this machine has, for the profile editor's choice.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendEncoder {
    /// `h264`, `h265`.
    pub codec: String,
    /// The catalogue's id, `h264-nvidia`, `x264`.
    pub id: String,
    /// `gpu` or `cpu`.
    pub on: String,
}

/// `headend.export`: the channels kept here in Flussonic's config language.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendExport {
    /// What the text cannot say, one line each: a profile setting Flussonic
    /// has no word for.
    pub notes: Vec<String>,
    pub text: String,
}

/// `headend.import`'s answer: the report, then what was made.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendImportReport {
    pub converted: i64,
    pub copied: i64,
    pub disabled: i64,
    pub dry_run: bool,
    /// The Flussonic config this station follows, when it follows one. A
    /// channel made by an import is kept by the station, not in that file,
    /// and the file's own streams are not touched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following: Option<String>,
    pub notes: Vec<ImportNote>,
    /// `show.add_many`'s answer for these shows: on a dry run what would be
    /// made, what it costs and what would be refused; otherwise what was.
    pub shows: ShowAddManyResult,
    /// `pasted text`, or the path that was read.
    pub source: String,
    pub streams: Vec<ImportedStream>,
}

/// `headend.import`. One of `text` and `path`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendImportRequest {
    /// What a `transcoder deinterlace=false`, or a line with no
    /// `deinterlace`, means. Left out: `[headend] flussonic_deinterlace`,
    /// which is `auto` unless set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deinterlace: Option<DeinterlaceMode>,
    /// What a `transcoder deviceid=N` means. Left out: `[headend]
    /// flussonic_deviceid`, which is `spread` unless set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deviceid: Option<DeviceIdMode>,
    /// Left out: true. Read the config, price its shows and make nothing.
    /// False makes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Or a file on the station's machine, such as
    /// `/etc/flussonic/flussonic.conf`, read by the station.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The config's text, as pasted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// `headend.channel.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendSetup {
    /// Every channel: the ones kept here, then the followed file's.
    pub channels: Vec<ChannelEntry>,
    /// The video encoders the planner may pick, GPU ones first.
    pub encoders: Vec<HeadendEncoder>,
    /// The Flussonic config this station follows, when it follows one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following: Option<String>,
    /// The NVIDIA GPUs a channel may be put on, by CUDA device index. Empty
    /// on a machine with none.
    pub gpus: Vec<u32>,
    /// The built in profiles, then the ones saved here.
    pub profiles: Vec<TranscodeProfile>,
}

/// `headend.status`: whether this station runs in headend mode.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeadendStatus {
    /// The file it follows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// True while the station follows a Flussonic config
    /// (`godwinmix headend --flussonic FILE`).
    pub following: bool,
    /// Where Flussonic's URLs and API answer, `address:port`.
    pub listeners: Vec<String>,
    /// The Flussonic style log, when one is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
    /// What a reader of this answer can do next, in one sentence.
    pub note: String,
    /// Of those, the ones running as a show.
    pub shows: i64,
    /// Streams in the file as last read.
    pub streams: i64,
}

/// Everything in the document that is not a scene or an item: the name, the
/// canvas, the collection's parameters, the transitions it carries, the assets
/// and the source labels.
///
/// It is not a record and it has no id, so it cannot be diffed the way the
/// tree is. It is carried whole, because it is small and because the
/// alternative is that a command touching only the header produces an empty
/// patch and is thrown away by `edit`, which is exactly what used to happen to
/// `scene.params.set`, `source.set` and `source.group`: all three answered with
/// the change and none of them kept it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Header {
    pub assets: BTreeMap<String, Value>,
    pub canvas: Canvas,
    pub name: String,
    pub params: Value,
    pub sources: BTreeMap<String, Value>,
    pub transitions: Vec<Transition2>,
}

/// The header as it was and as it is.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeaderChange {
    pub after: Header,
    pub before: Header,
}

/// A show's health.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Health {
    /// Every alarm that holds now, oldest first.
    pub alarms: Vec<Alarm>,
    pub state: HealthState,
}

/// `event/health`, from a show that composites, about itself. The station
/// sends it on to clients as `event/show.health` with the show's id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthEvent {
    pub health: Health,
}

/// The one word a monitoring wall colours a row by.
pub type HealthState = String;
/// The values api_level 1 knows for [`HealthState`].
pub const HEALTH_STATE_VALUES: &[&str] = &["ok", "warning", "alarm", "off"];

/// `program.history`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryRequest {
    /// How many takes to return, newest first. At most 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// `scene.undo` and `scene.redo`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryRequest2 {
    /// Go ahead even where somebody else changed the same item after you,
    /// putting your version back over theirs. Without it such a step is
    /// refused with who changed what in `data.conflicts`, and stays on your
    /// stack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
}

/// `scene.undo` and `scene.redo`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryStep {
    pub patch: Patch,
    pub redo: i64,
    /// How many steps are still on each of your stacks, so a UI greys out a
    /// button.
    pub undo: i64,
}

/// An `hls://` output's params, as an `hls/output` takes them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HlsOutputParams {
    /// `keyed` (the default) or `open`: whether a player needs the viewer key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
    /// true: parts of 333 ms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_latency: Option<bool>,
    /// With `access = "open"`, answer players outside loopback and the
    /// private networks too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_public: Option<bool>,
    /// LL-HLS part, 0 for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_ms: Option<u32>,
    /// 500 to 10000, default 2000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_ms: Option<u32>,
    /// `cmaf` (the default), `ts` or `both`: which segments are made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<String>,
    /// 16 characters or more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer_key: Option<String>,
    /// Seconds kept, default 30.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<u32>,
}

/// A UUID in the hyphenated form. Minted ids are version 7 (time ordered); ids derived from a layout are version 8.
pub type Id = String;

/// An id on its own: `source.get`, `source.remove`, `output.remove`,
/// `output.reconnect`, `media.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IdRequest {
    pub id: String,
}

/// A line the import read and does not act on, or acts on differently.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportNote {
    /// `ignored`: nothing in GodwinMix uses it. `not_carried`: understood,
    /// and GodwinMix does something else, which `what` says.
    pub kind: String,
    /// 0 when the note is about the whole config.
    pub line: i64,
    /// `global`, or `stream NAME`.
    pub scope: String,
    pub what: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportObsRequest {
    /// Add the sources the scenes draw, each through `source.add`. Left out,
    /// only the scenes are added and the answer carries a `[[sources]]` block
    /// in `config_toml` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_sources: Option<bool>,
    /// The collection JSON itself, as text: what a page reads from the file
    /// the person picked. Give this or `path`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// The collection JSON exported from OBS (Scene Collection, Export), as a
    /// path on the machine the core is running on. Give this or `content`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportReport {
    /// The `[[sources]]` block for a config file. Only for an import that did
    /// not add the sources itself, which is what the command line wants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_toml: Option<String>,
    /// With `add_sources`: the sound filters put on the added sources, by id.
    /// A sound filter stays on its source, as in OBS; one the mixer refused is
    /// in `skipped` with its reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters_added: Option<Vec<String>>,
    /// OBS attaches a filter to a source, so a camera keyed in one scene is
    /// keyed in all of them. Here filters belong to the item, so a source
    /// filter is copied onto each placement and each copy is named here. This
    /// is the one thing an import changes the meaning of, so it is reported
    /// rather than left for somebody to find on air.
    pub filters_duplicated: Vec<FilterReport>,
    pub items: i64,
    /// The scenes that were added, by the names they ended up with.
    pub scenes: Vec<String>,
    /// What could not be brought across, and why, one line each.
    pub skipped: Vec<String>,
    /// Every OBS source and what became of it: carried across, needing a
    /// plugin that is not installed, or skipped with the reason.
    pub source_report: Vec<SourceReport>,
    /// The sources the collection needs, by id. Without `add_sources` they
    /// have to be added separately.
    pub sources: Vec<String>,
    /// With `add_sources`: the sources added to the mixer, by id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources_added: Option<Vec<String>>,
    /// With `add_sources`: the sources that were not added, each with why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources_not_added: Option<Vec<SourceNotAdded>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportRequest {
    /// Answer with what would change and change nothing. True unless false is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// The project: the object `project.export` answered with, or its text.
    pub file: Value,
    /// Also write the file's machine settings: addresses, folders, hardware.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<Mode>,
}

/// `scene.import`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportRequest2 {
    /// The bundle: a `.zip` or the directory it unpacks to, as a path on the
    /// machine the core is running on.
    pub path: String,
}

/// What `scene.import` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportedReport {
    /// Where the assets were written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets_at: Option<String>,
    /// What the bundle said about itself.
    pub bundle: Bundle,
    pub items: i64,
    /// Plugins the collection needs that this core has not got. The scenes
    /// still came across; those items will draw nothing until it does.
    pub missing_plugins: Vec<String>,
    /// Assets that did not come across, with the items that draw them. Empty
    /// when everything landed.
    pub relink: Vec<Relink>,
    /// The scenes that were added, by the names they ended up with.
    pub scenes: Vec<String>,
}

/// One `stream` of the config, as the show it becomes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportedStream {
    /// No `transcoder`: the input is served as it comes.
    pub copy: bool,
    /// `disabled true`: the show is made and stopped.
    pub disabled: bool,
    /// The show's input, as `show.add` takes it, with any password in an
    /// address shown as `***`.
    pub input: Value,
    /// Flussonic's name, the show's name when it is made.
    pub name: String,
    /// The show's outputs: the HLS output with its params and rendition,
    /// then one per `push`.
    pub outputs: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// What a show without compositing takes in. A show that composites makes
/// its input its one source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputSpec {
    /// Switched to when the input stalls, and back when it returns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<BackupInput>,
    /// Per transport: `interface` for multicast, `latency` for SRT,
    /// `passphrase`. Passed to the host as given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BTreeMap<String, Value>>,
    /// The MPEG-TS program of a feed that carries several. Left out: the
    /// first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<u16>,
    /// `udp://@239.1.1.1:5000`, `srt://...`, `rtmp://host/app/key`,
    /// `rtsp://...`, `https://.../x.m3u8`, `file:///clip.ts`, `rist://...`,
    /// or a channel's stream, `channel:<app>/<stream>`.
    pub uri: String,
}

/// What the input is doing, as the host last counted it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputStats {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_channels: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    /// The first sound track's peak in dBFS over a short burst, measured
    /// about once a second while the show's alarms are on or its picture is
    /// asked for; -120 is digital silence. Left out while unmeasured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_peak_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc_errors: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kbps: Option<u32>,
    /// Between the last two keyframes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyframe_ms: Option<u64>,
    /// Since the last frame arrived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_frame_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packets_lost: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// One running instance and its cost.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceRecord {
    pub buffers_dropped: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<f64>,
    pub instance: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_latency_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// The plugin it belongs to. Carried on the instance as well as on the
    /// plugin, because `plugin.stats` is a flat list and a caller holding one
    /// row should not have to go back for the name.
    pub plugin: String,
    pub provide: String,
    pub restarts: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rss_bytes: Option<u64>,
    pub state: String,
}

/// One invite, without its key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Invite {
    /// The mix minus bus the guest hears, `guest-<id>`: the programme
    /// without the guest, with talkback added while it is held.
    pub bus: String,
    /// When it was made, RFC 3339.
    pub created: String,
    /// When it stops letting the guest in, RFC 3339. The guest is let go then.
    pub expires: String,
    /// A slug, made from the name unless one was given.
    pub id: String,
    /// What the guest is called on screen and in the desk.
    pub name: String,
    /// The mixer source the guest's camera is, `guest-<id>`. It exists from
    /// the guest's first offer until the invite goes.
    pub source: String,
    pub state: GuestState,
    /// Whether talkback is held into this guest's return now.
    pub talkback: bool,
}

/// `guest.invite.create`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InviteCreateRequest {
    /// The address the link starts with, such as `https://studio.example.com`,
    /// for a mixer reached through a name or a tunnel. Left out, the first
    /// https address of this machine that is not loopback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// How long the invite lasts, in seconds. One day when left out; at most
    /// thirty days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in_secs: Option<u64>,
    /// A slug for the invite. Made from the name when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The guest's name, as it should appear on screen. 1 to 64 characters.
    pub name: String,
}

/// What `guest.invite.create` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InviteCreated {
    pub id: String,
    pub invite: Invite,
    /// The `/join/` page with the guest's id and key in the fragment, which a
    /// browser never sends to a server.
    pub link: String,
    /// Set when no guest on another device could open the link as it stands,
    /// with what to change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The link as a QR code, an SVG document a page can show as it is.
    pub qr_svg: String,
}

/// `guest.invite.revoke` and `guest.invite.link`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InviteIdRequest {
    pub id: String,
}

/// The link to send a guest, and the same as a QR code.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InviteLink {
    pub id: String,
    /// The `/join/` page with the guest's id and key in the fragment, which a
    /// browser never sends to a server.
    pub link: String,
    /// Set when no guest on another device could open the link as it stands,
    /// with what to change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The link as a QR code, an SVG document a page can show as it is.
    pub qr_svg: String,
}

/// What `guest.invite.revoke` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InviteRevoked {
    pub revoked: Invite,
}

pub type ItemEdge = String;
/// The values api_level 1 knows for [`ItemEdge`].
pub const ITEM_EDGE_VALUES: &[&str] = &["left", "right", "top", "bottom"];

/// `scene.item.filter.set` and `remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemFilterRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    /// Turn a filter off without taking it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The filter's name, or its position in the item's chain from 0.
    pub filter: String,
    pub item: String,
    pub params: BTreeMap<String, Value>,
    pub scene: String,
}

/// An item's props, which is an `Item` with the children lifted out into their
/// own records.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemProps {
    pub audio: Audio,
    pub bind: BTreeMap<String, Value>,
    pub blend: Blend,
    pub content: FlatContent,
    pub crop: Crop,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enter: Option<ItemTransition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit: Option<ItemTransition>,
    pub filters: Vec<Filter>,
    pub locked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub opacity: f64,
    pub transform: Transform,
    pub visible: bool,
}

/// Anything that names one item.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    /// The item's name or its id.
    pub item: String,
    pub scene: String,
}

/// `scene.item.schema`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemSchemaRequest {
    /// The item type: a graphic id like `ograf/lower-third`, or a plugin
    /// provide like `camera/source`.
    #[serde(rename = "type")]
    pub r#type: String,
}

/// One way on or off the canvas for one item.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemTransition {
    /// How long it takes, in milliseconds. 300 by default, ten seconds at
    /// most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u32>,
    /// linear, ease-in, ease-out or ease-in-out (the default).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub easing: Option<String>,
    /// For slide and wipe, the canvas edge it comes in from or goes out to:
    /// left (the default), right, top or bottom.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<ItemEdge>,
    /// Also play it when a scene holding this item is taken, in place of the
    /// scene's own transition for this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_take: Option<bool>,
    /// cut, fade, slide, zoom, wipe or hold. `hold` keeps the item as it is
    /// for `duration_ms` and then takes it away, for a graphic whose own
    /// animation is its way out.
    #[serde(rename = "type")]
    pub r#type: ItemTransitionKind,
}

pub type ItemTransitionKind = String;
/// The values api_level 1 knows for [`ItemTransitionKind`].
pub const ITEM_TRANSITION_KIND_VALUES: &[&str] = &["cut", "fade", "slide", "zoom", "wipe", "hold"];

/// `scene.item.align`, `distribute`, `fit_to_canvas`, `cover_canvas`,
/// `arrange_grid`, `match_size`, `group`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemsRequest {
    /// `distribute`: horizontal or vertical.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axis: Option<String>,
    /// `arrange_grid`: how many columns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cols: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub easing: Option<String>,
    /// `align`: left, right, top, bottom, center-x, center-y.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<String>,
    /// Item names or ids.
    pub items: Vec<String>,
    /// `group`: what to call the group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub scene: String,
    /// A client's own sequence number, echoed on the patch. See
    /// `SetItemRequest::seq`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
    /// `match_size`: the item to match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// What `channel.key.add` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyAdded {
    pub key: NewKey,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyColor {
    /// "#rrggbb".
    pub color: String,
    /// "point" for the colour at a point, "green" or "blue" for a screen.
    pub found: String,
    /// For a screen, the share of the picture it covers, 0 to 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share: Option<f32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyColorRequest {
    /// The source id.
    pub id: String,
    /// "green" or "blue" to look for that screen only. Either when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    /// 0 to 1 across the source's picture. With `y`, the colour there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    /// 0 to 1 down the source's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

/// The keys on air, bottom first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyListing {
    pub keys: Vec<KeyRecord>,
}

/// How a publisher gives its key.
pub type KeyMode = String;
/// The values api_level 1 knows for [`KeyMode`].
pub const KEY_MODE_VALUES: &[&str] = &["query", "stream"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyRecord {
    pub id: String,
    pub name: String,
}

/// What `channel.key.reveal` answers: the key itself, and nothing a list
/// would carry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyRevealed {
    pub secret: String,
}

/// `program.key.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeySetRequest {
    /// True to put it on air, false to take it off.
    pub on: bool,
    /// The scene to put on air as a key, or take off, by name or by id.
    pub scene: String,
    /// How the key comes and goes: a name or {type, duration_ms, params}, as
    /// in `program.take`. A fade of 300 ms when absent; `"cut"` for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<Transition>,
}

/// A custom ladder.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LadderRef {
    pub ladder: Vec<RenditionRequest>,
}

/// A scene's geometry, for copying onto another one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub canvas: Canvas,
    pub items: Vec<LayoutItem>,
    /// The scene it came from, for a message.
    pub scene: String,
}

/// `scene.layout.copy` and `paste`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutClipboardRequest {
    /// What `scene.layout.copy` answered with.
    pub layout: Value,
    /// `name` matches item names first and falls back to slot order; `order`
    /// uses slot order alone.
    #[serde(rename = "match")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#match: Option<String>,
    pub scene: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutInfo {
    /// What the layout calls its own scene, which is the nearest thing it has
    /// to a description.
    pub description: String,
    pub name: String,
    /// The whole JSON Schema, so a client renders an inspector from it.
    pub params: Value,
    /// The parameters that take a source id, in the order sources are poured
    /// into them.
    pub sources: Vec<String>,
}

/// One item's geometry: everything about where it sits and nothing about what
/// it shows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutItem {
    pub crop: Crop,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub opacity: f64,
    pub transform: Transform,
    pub visible: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutListing {
    pub layouts: Vec<LayoutInfo>,
}

/// The ceilings a client should plan against rather than discover by being
/// refused.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Limits {
    /// How many events the bus holds before a slow client is told to resync.
    pub event_queue: i64,
    /// Longest any method blocks before it answers. The tightest client
    /// default in the wild, so nothing here can time out a client that used
    /// its own.
    pub max_call_secs: u64,
    /// Loudest a fader can be asked for. Out of range is clamped to this
    /// rather than refused.
    pub max_gain: f64,
    /// Longest `idempotency_key` accepted, in bytes.
    pub max_idempotency_key_bytes: i64,
    /// Largest upload the media endpoint accepts, in bytes.
    pub max_upload_bytes: i64,
}

/// Where on the watch page a link's button sits.
pub type LinkPlace = String;
/// The values api_level 1 knows for [`LinkPlace`].
pub const LINK_PLACE_VALUES: &[&str] = &["below", "over"];

/// One listener a channel needs, and whether it is open now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Listener {
    /// The channels it is open for. Empty when nothing needs it.
    pub because: Vec<String>,
    /// The last port of a range, for WebRTC media.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_port: Option<u16>,
    /// Bound to 127.0.0.1 only, so nothing off this machine reaches it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loopback: Option<bool>,
    pub open: bool,
    pub port: u16,
    /// Why it is not open although a channel wants it, and what to do.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// `rtmp`, `rtmps`, `srt`, `whip`, `webrtc` (the media ports WHIP
    /// sessions use) or `relay` (the RTMP port on the loopback alone, for the
    /// mixer's own sources, while no channel has RTMP on).
    pub protocol: String,
    /// `tcp` or `udp`.
    pub transport: String,
}

/// `prompter.load`: put a script on the prompter, paused at the top.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoadRequest {
    pub id: String,
    /// Start playing at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub play: Option<bool>,
}

/// `log.gst`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogGstRequest {
    /// `GST_DEBUG` spelling: `rtmp2src:6,rtpjitterbuffer:5`.
    pub categories: String,
    /// How long before it goes back down. A minute by default, which is long
    /// enough to reproduce a fault and short enough that a forgotten firehose
    /// stops on its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
}

/// What `log.gst` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogGstResult {
    /// The categories actually raised, which is what the caller asked for
    /// with anything GStreamer does not know dropped.
    pub categories: Vec<String>,
    pub duration_secs: u64,
}

/// `log.set`. Name an instance or a target, not both.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LogSetRequest {
    /// A plugin instance: a source or an output id. Its lines carry the id,
    /// so raising this one raises only that camera.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    /// `off`, `error`, `warn`, `info`, `debug`, `trace`, or `default` to stop
    /// overriding this one.
    pub level: String,
    /// A module path prefix such as `godwinmix::mixer`. The longest match
    /// wins, so a more specific override still beats a broader one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// `prompter.set`: change how the text looks. Only what is named changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LookRequest {
    /// Where the cue line sits, 0.1 to 0.9 of the height from the top.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cue: Option<f64>,
    /// Characters a row holds, 12 to 80. Fewer is bigger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_chars: Option<u32>,
    /// Percent of the width left on each side, 0 to 30.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mirror: Option<bool>,
}

/// One LUT the library has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutEntry {
    /// For a built in, what it is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// `camera` for a log to Rec.709 conversion, `look` for a built in grade,
    /// `imported` for one brought in with `lut.import`.
    pub group: String,
    /// The slug a filter names it by: `lut = "teal-orange"`.
    pub name: String,
    /// Points a side of its cube, or the length of a 1D table.
    pub size: i64,
    pub title: String,
}

/// `lut.import`: a file on the mixer's machine.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutImportRequest {
    /// The slug to keep it under. Taken from the file name when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// An absolute path, or a name in the media library (where `media.upload`
    /// puts a file): a `.cube`, a `.3dl` or a `.png`.
    pub path: String,
    /// What the UI calls it. The file's own title, or its name, when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutImported {
    pub lut: LutEntry,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutList {
    /// Files in the library that would not read, each with the reason.
    pub errors: Vec<String>,
    /// What `lut.import` reads.
    pub formats: Vec<String>,
    pub luts: Vec<LutEntry>,
    pub presets: Vec<LutPreset>,
}

/// `lut.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutListRequest {
    /// `camera`, `look` or `imported` to see only those.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// `lut.remove` and `lut.preset.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutNameRequest {
    pub name: String,
}

/// A saved look: a LUT, how much of it, and a colour correction before it.
/// Anything left out is the filter's default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutPreset {
    /// 0 to 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// -1 to 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<f64>,
    /// -4 to 4.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contrast: Option<f64>,
    /// -3 to 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamma: Option<f64>,
    /// -180 to 180.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hue_shift: Option<f64>,
    /// The LUT, by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lut: Option<String>,
    /// A slug, made from what is given: "Church Warm" is kept as `church-warm`.
    pub name: String,
    /// -1 to 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saturation: Option<f64>,
    /// -1 greener to 1 more magenta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tint: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// -1 cooler to 1 warmer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warmth: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutPreview {
    /// A JPEG as a data URL, ready for an `<img src>`.
    pub image: String,
    /// `lut` or `preset`.
    pub kind: String,
    /// The LUT or preset name.
    pub name: String,
}

/// `lut.preview`: small pictures of looks, on a source or on a test card.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutPreviewRequest {
    /// The amount each LUT is shown at, 0 to 1. 1 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// LUT names. Every LUT in the library when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luts: Option<Vec<String>>,
    /// Preset names, previewed after the LUTs.
    pub presets: Vec<String>,
    /// The source to show them on. A test card of skin, sky, foliage and
    /// greys when absent or when the source has no picture yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Width of each picture in pixels, 64 to 640. 240 when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LutPreviews {
    /// For a source, whether its picture looks like a log recording (flat,
    /// grey, no deep blacks). The camera conversions are for those only: on
    /// a normal camera they push skin bright and red.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_like: Option<bool>,
    /// The picture with no look, to compare against.
    pub original: String,
    pub previews: Vec<LutPreview>,
    /// The source the pictures show, or absent for the test card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// `machine.status`'s answer: the box, not one process.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MachineStatus {
    pub cores: u32,
    /// Every process on the machine, percent of all cores, over the last
    /// second. Left out until two readings have been taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_pct: Option<f64>,
    pub host_name: String,
    /// One, five and fifteen minutes, where the system keeps them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_average: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_available_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_total_mib: Option<u64>,
    /// Since this process started.
    pub process_uptime_secs: u64,
    /// Since the machine booted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uptime_secs: Option<u64>,
}

/// Which point `replay.mark` sets.
pub type MarkPoint = String;
/// The values api_level 1 knows for [`MarkPoint`].
pub const MARK_POINT_VALUES: &[&str] = &["in", "out"];

/// `replay.mark`. With `point` it sets an in or an out point; with
/// `seconds` alone it makes a whole event of the last that many seconds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MarkRequest {
    /// The angle it was seen on, which playback starts from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    /// A name for the event. Its id when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<MarkPoint>,
    /// For an in point, how many seconds before now it goes. For a whole
    /// event, how long it is. 0 is now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
}

/// `scene.history.mark`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MarkRequest2 {
    /// What to call the group of changes that follows. Omit it to end the
    /// group, so the next change is its own undo step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// A place in a script a person can jump to: a line that starts with `#`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Marker {
    /// The words after the `#`, or `marker <n>` for a bare `#`.
    pub name: String,
    /// The row it starts on.
    pub row: u32,
}

/// A master fader and mute.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MasterConfig {
    /// 0.0 silent, 1.0 unity, up to 10.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
}

/// `audio.master.set`. Only what is named moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MasterSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
}

/// A rendition that follows a larger source's size, up to a limit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MatchSource {
    /// The bitrate at `max_height`. Left out, the rendition's own bitrate
    /// grown by the picture's area, so 1500 kbit/s at 720p is 3375 at 1080p.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<u32>,
    /// The tallest picture made, such as 1080.
    pub max_height: u32,
}

/// One tag and how many files have it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaCount {
    pub count: i64,
    pub name: String,
}

/// `media.folder.add`: make a folder, and any above it that are missing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaFolderAddRequest {
    /// `Sermons`, or `Sermons/2026` to make one inside another.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// One folder, as `media.folder.list` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaFolderCount {
    /// Files right in it.
    pub files: i64,
    /// `Sermons/2026`.
    pub path: String,
    /// Files anywhere under it, its own included.
    pub total: i64,
}

/// `media.folder.move`: rename a folder, move it into another, or both.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaFolderMoveRequest {
    /// Move it even while a file in it is on programme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    /// The folder to put it in, `""` for the top. Left out, it stays where
    /// it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub into: Option<String>,
    /// The folder as it is now: `Sermons/2026`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its new name. Left out, it keeps its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// `media.folder.remove`: what happens to what is inside is asked for, never
/// assumed. No media file is ever deleted.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaFolderRemoveRequest {
    /// `up` moves its files and folders into the folder above it; `top`
    /// moves them to the top of the library.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contents: Option<String>,
    /// Remove it even while a file in it is on programme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// The answer to `media.folder.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaFolders {
    /// Every folder, sorted by path, empty ones included.
    pub folders: Vec<MediaFolderCount>,
    /// Every tag in use, the most used first.
    pub tags: Vec<MediaCount>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codec: Option<String>,
    /// Where a conversion of this file stands, None when none was asked for in
    /// this process's lifetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversion: Option<ConversionState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_path: Option<String>,
    /// None when the file could not be inspected; it is still listed, because
    /// an operator would rather see a clip they cannot read the length of than
    /// wonder why it is missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The converted copy's absolute path when one exists on disk. This is
    /// what "add as source" should prefer over `path`.
    /// Whether the moov atom comes first (a player can start before the whole
    /// file arrives). None for a non-ISO container, never a reason to convert
    /// on its own. See `convert::moov_first`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faststart: Option<bool>,
    /// The folder it is in, `Sermons/2026`, absent at the top of the
    /// library. See `media_org`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    pub has_audio: bool,
    pub has_video: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Name shown in the UI, relative to the library root.
    pub name: String,
    /// Absolute path, which is what gets handed back to the ad break API.
    pub path: String,
    /// Why it is not, in words an operator can act on. Empty when it is.
    pub reasons: Vec<String>,
    pub size_bytes: u64,
    /// Its tags, in the case each was first typed. Kept in
    /// `.godwinmix-media.json` beside the files.
    pub tags: Vec<String>,
    /// Short codec name of the first video stream ("h264", "vp9"), None when
    /// there is no video or it could not be inspected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_codec: Option<String>,
    /// True when the file needs no conversion to play in a browser: H.264 plus
    /// AAC (or no audio) in an MP4. See `convert::web_safety`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_safe: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `media.list`. Every filter is optional and they all have to match.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaListRequest {
    /// Only the files in this folder: `Sermons/2026`. `""` is the top of the
    /// library. Left out, every file in the tree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Words that each have to appear in the file's path or its tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// With `folder`: the files in its subfolders too, any depth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subfolders: Option<bool>,
    /// Only the files with this tag, or with every one of these tags:
    /// `"easter"`, `["easter", "choir"]` or `"easter, choir"`.
    pub tag: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaListing {
    /// True when the folder was not there and this listing made it, so a
    /// client can say "made the media folder" once instead of nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<bool>,
    pub dir: String,
    /// Set when the directory itself could not be read, so the UI can say why
    /// the list is empty instead of just showing nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Every folder in the library, `Sermons/2026` style, sorted, empty ones
    /// included.
    pub folders: Vec<String>,
    pub items: Vec<MediaItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaMove {
    pub from: String,
    pub to: String,
}

/// `media.move`: move files into a folder, rename one, or both. The files
/// move on disk; sources that use them are pointed at the new place.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaMoveRequest {
    /// The folder to move them into: `Sermons/2026`, or `""` for the top.
    /// Left out, they stay in their folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Move a file even while it is on programme. The source playing it
    /// is pointed at the new place, which restarts it on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    /// One file, by its path in `media.list`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Several files at once.
    pub names: Vec<String>,
    /// A new file name, keeping a clip or picture extension. One file only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_name: Option<String>,
}

/// What moved, and what was changed to follow it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaMoved {
    /// Each move, old path to new, relative to the media folder.
    pub moved: Vec<MediaMove>,
    /// What was pointed at the new places, in words: `source intro`.
    pub updated: Vec<String>,
}

/// `media.tag`: change the tags of one file or several. Only what is named
/// changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaTagRequest {
    /// Tags to add, keeping the ones they have.
    pub add_tags: Value,
    /// One file, by its path in `media.list`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Several files at once.
    pub names: Vec<String>,
    /// Tags to take off, keeping the rest.
    pub remove_tags: Value,
    /// Their tags from now on, replacing the ones they have. `[]` clears them.
    pub tags: Value,
}

/// One file and its tags, as `media.tag` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaTagged {
    pub name: String,
    pub tags: Vec<String>,
}

/// `event/meters`: the programme bus and every source, in one message at 10
/// per second, rather than one message per meter as the legacy stream sends.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meters {
    /// Peak dBFS per channel, per audio bus id, after the bus master. Left out
    /// while there are no buses.
    pub buses: BTreeMap<String, Value>,
    /// Peak dBFS per channel on the programme bus.
    pub program: Vec<f64>,
    /// Peak dBFS per channel, per source id.
    pub sources: BTreeMap<String, Value>,
}

/// `source.missing`: the ids a scene draws, or none for every source the
/// mixer knows is not running.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MissingRequest {
    pub ids: Vec<String>,
}

/// One source that is not running, and what would bring it back.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MissingSource {
    /// The button that fixes it, when the error carries one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ErrorAction>,
    /// The error it failed with, which names the next step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// True when `source.restore` can ask for it again.
    pub restore: bool,
    /// The kind, such as `camera/source`, when the mixer knows it.
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    pub why: MissingWhy,
}

/// Why a source is not running.
pub type MissingWhy = String;
/// The values api_level 1 knows for [`MissingWhy`].
pub const MISSING_WHY_VALUES: &[&str] = &["failed", "not_started", "removed", "unknown"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MixerStatus {
    /// Present while an ad break is armed or running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad: Option<AdStatus>,
    /// The programme master, the buses and the cue marks. Left out by a core
    /// that has no audio desk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioStatus>,
    pub backend: BackendInfo,
    pub multiview: MultiviewStatus,
    pub outputs: Vec<OutputStatus>,
    /// Source currently on program, or None while the slate is showing. A
    /// scene of one full canvas item reports that item's source here too, so
    /// anything written against this before scenes existed still reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// Program pipeline running time. Cues are scheduled against this, not
    /// against wall clock, so a client can place a break on a known frame.
    pub running_time_ms: u64,
    /// The scene on air, when one was taken by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    pub sources: Vec<SourceStatus>,
    pub uptime_secs: u64,
}

pub type Mode = String;
/// The values api_level 1 knows for [`Mode`].
pub const MODE_VALUES: &[&str] = &["replace", "merge"];

/// `scene.item.move` and `scene.item.copy`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MoveItemRequest {
    pub item: String,
    pub scene: String,
    /// The scene it is going to.
    pub to_scene: String,
}

/// `ext.multiview`. Accepts `false` to mean off, or an object.
pub type MultiviewExt = Value;

/// `event/multiview.layout`: how to read the binary frames that follow.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MultiviewLayout {
    pub cells: Vec<CellAssignment>,
    pub height: i32,
    /// Stable for as long as the cells are unchanged, and carried in the
    /// header of every frame, so a client that falls behind can tell which
    /// layout a late frame belongs to.
    pub id: u32,
    pub width: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MultiviewStatus {
    /// Cell index to source id, in reading order. Cell 0 is the program return
    /// when it is enabled.
    pub cells: Vec<CellAssignment>,
    pub cols: u32,
    pub enabled: bool,
    /// Frame rate of the mosaic, so the UI can size its own expectations.
    pub fps: i32,
    pub height: i32,
    pub rows: u32,
    pub width: i32,
}

/// `media.convert` and `media.remove` name a file rather than an id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NameRequest {
    /// File name as it appears in the media listing. The REST layer puts it
    /// in the path, where the transform rule calls it `id`, so both spellings
    /// are read.
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkShareRequest {
    /// True lets phones and other computers on the same network reach this
    /// mixer. False keeps it to this computer.
    pub enabled: bool,
}

/// A key as it is made, with its secret. Afterwards only an admin gets the
/// secret again, one key at a time, from `channel.key.reveal`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NewKey {
    pub id: String,
    pub label: String,
    /// The key. A list never carries it; `channel.key.reveal` reads it back.
    pub secret: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeInstance {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub instance: String,
    pub latency_ms: u32,
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeListing {
    /// Whether this core is listening for nodes at all.
    pub listening: bool,
    pub nodes: Vec<NodeView>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeName {
    /// The node's name, as it was enrolled.
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodePlugin {
    pub name: String,
    pub provides: Vec<String>,
    pub version: String,
}

/// What `node.get` reports about one node, and what `node.list` reports about
/// all of them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NodeView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub clock_jitter_ms: f64,
    pub clock_offset_ms: f64,
    pub clock_synced: bool,
    /// Milliseconds since the last heartbeat. The same number
    /// `gmx_node_heartbeat_age_ms` carries.
    pub heartbeat_age_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// The instances it is hosting right now.
    pub instances: Vec<NodeInstance>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// The plugins this node has, name and version.
    pub plugins: Vec<NodePlugin>,
    /// The provide ids this node can run, `<plugin>/<provide>`.
    pub provides: Vec<String>,
    /// `online`, `offline`, or `expected` for a node listed in the config that
    /// has never dialled in.
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// The OGraf manifest, in the subset this host reads.
///
/// Everything else the file carries is kept in `rest` and passed on: OGraf is
/// an EBU specification that will grow, and a key this build has not heard of
/// is a key a newer client may want. Dropping it here would make the core the
/// thing that has to be upgraded first.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ograf {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The graphic's own id, as the OGraf file gives it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The module the web component is in, relative to the manifest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The JSON Schema of the graphic's own data. What the inspector renders
    /// and what `scene.apply_graphic` fills by name.
    pub schema: Value,
    /// How many steps `playAction` walks through. One means in and out.
    #[serde(rename = "stepCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_count: Option<u32>,
    #[serde(rename = "supportsNonRealTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_non_real_time: Option<bool>,
    #[serde(rename = "supportsRealTime")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports_real_time: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// `on_loss` on a source: what to show when it goes down.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnLoss {
    /// Seconds to hold the last frame before switching. 0 switches at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_secs: Option<f64>,
    /// The source shown instead: any source id this mixer has, a camera, a
    /// looping clip, a still or a graphic. When it is down too, its own
    /// `on_loss` backup is used, if it has one.
    pub backup: String,
    /// How long the transition runs. Absent takes the transition's own
    /// default, 300 ms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// `auto` goes back once the source is steady again; `manual` stays on
    /// the backup until the operator calls `source.backup.return`.
    #[serde(rename = "return")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#return: Option<ReturnMode>,
    /// With `return = "auto"`, how long the source has to stay live before
    /// it goes back, so a feed that flickers does not flap the programme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_after_secs: Option<f64>,
    /// Any transition a take can name, or `cut`. `dissolve` is read as `fade`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
}

/// Where an item came from.
pub type Origin = String;
/// The values api_level 1 knows for [`Origin`].
pub const ORIGIN_VALUES: &[&str] = &["shipped", "agent", "uploaded"];

/// What went wrong the last time this destination tried.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputError {
    /// The sink's own words with the key cut out. Empty when it said nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// One or two sentences for a person: what happened and what to try.
    pub message: String,
    pub reason: OutputErrorReason,
}

/// The kinds of failure a client may want to tell apart.
pub type OutputErrorReason = String;
/// The values api_level 1 knows for [`OutputErrorReason`].
pub const OUTPUT_ERROR_REASON_VALUES: &[&str] = &["refused", "unreachable", "timed-out", "not-found", "rejected", "closed", "stalled", "other"];

pub type OutputState = String;
/// The values api_level 1 knows for [`OutputState`].
pub const OUTPUT_STATE_VALUES: &[&str] = &["stopped", "connecting", "live", "reconnecting", "failed"];

/// What one output is doing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputStats {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_millicores: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder: Option<String>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kbps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reconnects: Option<u32>,
    /// `copy`, or what the plan gave it, such as `h264 1280x720`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition_text: Option<String>,
    /// waiting, connecting, live, reconnecting, failed, or off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// What its picture goes through, in order: the decode, the scale and
    /// the encode, for an output that converts. Empty for a copy.
    pub steps: Vec<OutputStep>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputStatus {
    /// Why the last attempt to connect failed, while it is not connected.
    /// Cleared once it is live. See `output_error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<OutputError>,
    /// False while the address still carries a placeholder a preset wrote in
    /// for somebody to replace, such as `YOUR-STREAM-KEY`. The key itself
    /// never leaves the core, so this is how a client knows to put its own
    /// form up and say "needs a stream key" without ever seeing the key.
    ///
    /// True for an address with no key in it at all, an SRT one for instance,
    /// because there is nothing there for anybody to replace.
    pub has_key: bool,
    pub id: String,
    /// Seconds of encoded data waiting in the pre-muxer queue. A number that
    /// climbs and stays high means the destination cannot keep up.
    pub queue_secs: f64,
    pub reconnects: u32,
    /// Per kind data from whatever plugin owns this output. Empty for the
    /// RTMP outputs the core builds itself.
    /// What this output asked to be made, when it asked: a rendition
    /// request or a preset. Absent means the programme encoder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    /// Why the governor has this output's rendition stopped just now, while
    /// it has. The output stays connected and resumes by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shed: Option<String>,
    pub state: OutputState,
    pub uri_host: String,
    /// Anything this build does not know a name for.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// One step of an output's conversion.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputStep {
    /// The hardware family, `nvidia`, for a step that uses some.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accel: Option<String>,
    /// The GStreamer element that does it, `nvh264enc`, where the plan
    /// names one. A scale on the CPU leaves the choice to the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    /// Whether it runs on a GPU, its pictures in the GPU's memory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<bool>,
    /// `decode`, `scale` or `encode`.
    pub kind: String,
}

/// A sparse change to one item of a referenced scene.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Override {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    pub params: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform: Option<Transform>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
}

/// Where `source.page.navigate` goes.
pub type PageAction = String;
/// The values api_level 1 knows for [`PageAction`].
pub const PAGE_ACTION_VALUES: &[&str] = &["go", "back", "forward", "reload"];

/// A mouse button.
pub type PageButton = String;
/// The values api_level 1 knows for [`PageButton`].
pub const PAGE_BUTTON_VALUES: &[&str] = &["left", "middle", "right"];

/// One thing the operator did to the page.
pub type PageEvent = Value;

/// `source.page.input`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageInputRequest {
    /// What the operator did, oldest first.
    pub events: Vec<PageEvent>,
    /// Source id. A web page source drawn by the browser renderer.
    pub id: String,
}

/// What `source.page.input` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageInputResult {
    /// Events dropped because the renderer was not keeping up. Pointer moves
    /// are the usual ones, and the next move puts the pointer right.
    pub dropped: i64,
    pub id: String,
    /// Events handed to the renderer.
    pub sent: i64,
}

/// `source.page.navigate`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageNavigateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<PageAction>,
    /// Source id.
    pub id: String,
    /// The address for `go`: http or https. A bare host such as
    /// `example.com` is taken as https.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// What `source.page.navigate` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageNavigateResult {
    pub action: PageAction,
    pub id: String,
    /// The address the source keeps. For `go` the new one; otherwise the one
    /// it had, since back, forward and reload are not saved.
    pub url: String,
}

/// `scene.params.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParamsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    pub values: BTreeMap<String, Value>,
}

/// What changed in one transaction.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Patch {
    pub added: Vec<Record>,
    /// The client's own sequence number, echoed back.
    ///
    /// A drag cannot wait for a round trip, so the client kit draws the move
    /// itself and reconciles when the echo arrives. Without this it cannot
    /// tell an echo of the move it has already drawn past from a correction,
    /// and the handle rubber bands backwards under the cursor. Every geometry
    /// command carries a `seq`; this is that number coming back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_seq: Option<u64>,
    /// The collection's own properties, when they changed. Absent for the
    /// ordinary case, which is every command that moves an item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<HeaderChange>,
    /// What the client called this change, for a label in an undo menu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub removed: Vec<Id>,
    /// `document` today. `presence` (who is looking at what) is the other
    /// scope 11 section 4 names and is not implemented.
    pub scope: String,
    /// Monotonic, per core. A client that sees a gap asks for a fresh
    /// snapshot rather than guessing.
    pub seq: u64,
    /// Whoever asked for the change, so a client can suppress the echo of its
    /// own edits and not fight its own optimistic drawing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_client: Option<String>,
    pub updated: Vec<Update>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathCreateRequest {
    /// The new folder's name: one folder, no separators, not hidden.
    pub name: String,
    /// The folder to make it in, as `path.list` names it.
    pub parent: String,
}

/// One folder inside the one listed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathEntry {
    pub name: String,
    /// Absolute, ready to pass back as `path`.
    pub path: String,
    /// Whether the mixer can write into it.
    pub writable: bool,
}

/// One path `select` would take, with what it picks.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathExample {
    pub example: Value,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathListRequest {
    /// The folder to list. Absent, empty or `~` is the mixer's home folder; a
    /// relative path is taken from there, and a bare drive letter such as `D:`
    /// is the top of that drive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// What `path.list` and `path.create` answer with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathListing {
    /// The folders in it, sorted by name. Files are never listed.
    pub dirs: Vec<PathEntry>,
    /// One level up, or null at the top of a drive or of `/`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// The folder listed, absolute and with links resolved, written the way a
    /// person types it (`D:\Recordings`, never `\\?\D:\Recordings`).
    pub path: String,
    pub roots: Vec<PathRoot>,
    /// True when there were more than 500 and the rest were left out.
    pub truncated: bool,
    /// Whether the mixer can write into this folder.
    pub writable: bool,
}

/// A place the picker may start from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathRoot {
    /// `Home`, `Media folder` and `Config folder`, then on Windows each drive
    /// as `C:`, `D:`, and on Linux and macOS `Computer` for `/` and each
    /// volume mounted under `/Volumes`, `/media`, `/run/media` or `/mnt` by
    /// its folder name.
    pub label: String,
    pub path: String,
}

/// `feed.pause` and `feed.binding.pause`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PauseRequest {
    pub id: String,
    /// False starts it again. True when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
}

/// What `pipeline.dot` answers with on `/rpc`. The REST route serves the same
/// graph as `text/vnd.graphviz`, so `gmx dot | dot -Tsvg` needs no unwrapping.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PipelineDot {
    /// The graph itself, in the dot language.
    pub dot: String,
    pub pipeline: String,
}

/// Which pipeline to look at. A source id, an output id, `programme` or
/// `multiview`. `pipeline.list` says what is running.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PipelineRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Where an instance runs: core, in-process, sidecar, or node:<name>.
pub type Place = String;

/// One node of a plan, as the page draws it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanNode {
    pub cost: Cost,
    /// The catalogue id of the encoder, on an encode node.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder: Option<String>,
    /// Stable across plans: `encode:programme:h264:1280x720p30:2800k:g2000`.
    pub id: String,
    /// `source`, `copy`, `decode`, `scale`, `encode`, `audio-convert`,
    /// `audio-encode`, `mux`.
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<PlanReason>,
    /// The outputs it works for, each once (for a channel's plan, the
    /// destination ids), however many rungs of one ladder it serves.
    pub serves: Vec<String>,
    /// Set while the governor has this node stopped to keep what is on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shed: Option<String>,
}

/// Why the planner decided what it did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanReason {
    /// `hardware`, `software-only`, `device-full`, `shape-unsupported`,
    /// `copied`, `transcoded`.
    pub code: String,
    pub text: String,
}

/// `rendition.plan`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanRequest {
    /// `programme` (the default) or `channel:<id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanTotals {
    pub cpu_millicores: u32,
    pub devices: BTreeMap<String, Value>,
    pub egress_kbps: u32,
}

/// `rendition.plan`, and the `plan` of `event/rendition.plan`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanView {
    pub nodes: Vec<PlanNode>,
    pub totals: PlanTotals,
}

/// `prompter.play`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayRequest {
    /// Rows a second to play at. Left out keeps the speed it has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

/// `replay.play`: load an event, or the last seconds of an angle, into a
/// replay source and play it from the start.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayRequest2 {
    /// The angle to show. The event's own angle, then the first angle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    /// The event to play. Without one, the last `seconds` of the angle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// How far back to start when no event is named. 10 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    /// The source to play it on, added if it is not there. `replay` when
    /// left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// 1.0 is real time, 0.5 half speed, down to 0.1. 1.0 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// Put it on air once it is loaded, as `program.take` would.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take: Option<bool>,
    /// The transition for that take: a name such as `"fade"` or a stinger's
    /// object. A cut when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<Transition>,
}

/// What `replay.play` and `replay.set` answer with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayStatus {
    pub angle: String,
    /// How long it plays at this speed.
    pub duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// Where it is, in milliseconds of playback.
    pub position_ms: u64,
    /// The source it plays on.
    pub source: String,
    pub speed: f64,
}

/// The links of an output served as HLS from the control port, each with
/// the output's viewer key on it. A channel's watch link is one too:
/// `/hls/channel/<channel>/<destination>/index.m3u8?key=...`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Playback {
    /// `keyed` (a player needs the viewer key) or `open`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<String>,
    /// The same segments as a DASH MPD.
    pub dash_url_path: String,
    /// `/hls/viewers/master.m3u8?show=bbc-one&key=...`.
    pub master_url_path: String,
    /// The length segments are cut to, in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_ms: Option<u32>,
    /// Which segments a player can fetch: `cmaf`, `ts` or `both`. Left out
    /// where the server does not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<String>,
    /// Players that fetched something in the last two windows.
    pub viewers: u32,
}

/// The whole of one plugin, for an agent about to use it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginDescription {
    pub description: String,
    pub enabled: bool,
    pub hooks: Vec<String>,
    /// Every running instance of it, with what it costs.
    pub instances: Vec<InstanceRecord>,
    /// The manifest as JSON, every table of it.
    pub manifest: Value,
    pub name: String,
    /// Why it is not loaded, when it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// The kind of each of those, by id: `{"hls/player": "source"}`, so a
    /// picker offers a source whose id is not `source`.
    pub provide_kinds: BTreeMap<String, Value>,
    /// The type ids it contributes: what goes in `type` on a source, an output
    /// or a filter.
    pub provides: Vec<String>,
    /// Where it is installed.
    pub root: String,
    /// Per provide id, its settings schema.
    pub schemas: BTreeMap<String, Value>,
    /// Per provide id, the description line from its SKILL.md.
    pub skills: BTreeMap<String, Value>,
    /// Where it was installed from, as it was typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Its MCP tools, as `gmx_<plugin>_<tool>`. Reachable with `search_tools`;
    /// never in the hot list.
    pub tools: Vec<String>,
    /// What was checked about where this came from: "signed", "signed, digest
    /// only", or "custom, unreviewed". 06 section 4: an operator can only
    /// judge a plugin if the catalogue says what was checked.
    pub trust: String,
    /// The sentence behind the label.
    pub trust_detail: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginListing {
    pub plugins: Vec<PluginRecord>,
    /// Where plugins are read from on this machine.
    pub plugins_dir: String,
}

/// Anything that names one plugin.
///
/// The field is `id` because that is what the REST layer fills in from
/// `/api/v1/plugins/{id}`, and a plugin's id is its name: the namespace of
/// every id it contributes. `name` is accepted as well, for a JSON-RPC caller
/// who wrote the obvious thing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginName {
    pub id: String,
}

/// One plugin as the core reports it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginRecord {
    pub description: String,
    pub enabled: bool,
    pub hooks: Vec<String>,
    /// Every running instance of it, with what it costs.
    pub instances: Vec<InstanceRecord>,
    pub name: String,
    /// Why it is not loaded, when it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// The kind of each of those, by id: `{"hls/player": "source"}`, so a
    /// picker offers a source whose id is not `source`.
    pub provide_kinds: BTreeMap<String, Value>,
    /// The type ids it contributes: what goes in `type` on a source, an output
    /// or a filter.
    pub provides: Vec<String>,
    /// Where it is installed.
    pub root: String,
    /// Where it was installed from, as it was typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Its MCP tools, as `gmx_<plugin>_<tool>`. Reachable with `search_tools`;
    /// never in the hot list.
    pub tools: Vec<String>,
    /// What was checked about where this came from: "signed", "signed, digest
    /// only", or "custom, unreviewed". 06 section 4: an operator can only
    /// judge a plugin if the catalogue says what was checked.
    pub trust: String,
    /// The sentence behind the label.
    pub trust_detail: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginRemoved {
    /// What went with it, so a caller can see the blast radius.
    pub provides: Vec<String>,
    pub removed: String,
    pub tools: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginSettings {
    pub name: String,
    /// The JSON Schema every surface renders, one per provide.
    pub schemas: BTreeMap<String, Value>,
    pub settings: BTreeMap<String, Value>,
}

/// What `plugin.update` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginUpdated {
    pub from: String,
    /// How long the new build took to answer `initialize`.
    pub handshake_ms: u64,
    pub plugin: PluginRecord,
    pub to: String,
}

/// One client connected to `/rpc`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresenceClient {
    /// The client id, as scene patches carry it in `source_client`.
    pub client_id: String,
    /// A guess at the device from its User-Agent: "iPhone Safari",
    /// "Windows Chrome", "gmx CLI". Empty when it sent none.
    pub device: String,
    /// What to call it: the name the client gave itself with presence.set,
    /// else the token's label when the token has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The scene this client says it is editing, when it said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// When it connected, in milliseconds since the Unix epoch.
    pub since_ms: u64,
    /// The token it connected with.
    pub token: String,
    /// True for the connection asking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub you: Option<bool>,
}

/// `presence.list`, and the payload of `event/presence.changed`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresenceList {
    /// Every connected client, oldest connection first.
    pub clients: Vec<PresenceClient>,
}

/// `presence.set`: what this connection tells everybody else about itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresenceSetRequest {
    /// A name for this device that a person chose ("Sam's phone"). Omitted
    /// keeps the one it has; an empty string clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The scene this client is editing, by id or name. Null or omitted says it
    /// is editing none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

/// A preset named by id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetRef {
    pub preset: String,
}

/// `rendition.presets`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PresetsResult {
    pub presets: Vec<RenditionPreset>,
}

/// What `preview.close` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewClosed {
    pub closed: bool,
    pub target: String,
}

/// `ext.preview`. Either `"full"`, `false`, or an object.
pub type PreviewExt = Value;

/// `scene.preview.frame`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewFrameRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `preview.open {target}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewOpenRequest {
    /// `program`, or a source id.
    pub target: String,
}

/// `scene.preview.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewRequest {
    /// What Preview holds after a Take, for every client of this core:
    /// `same` (the default) keeps the scene just taken, `swap` arms the scene
    /// it replaced when the armed scene is taken. `program.take {}` takes
    /// what this leaves armed. Sent alone it changes the setting and nothing
    /// else; nothing is disarmed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_take: Option<AfterTake>,
    /// A draft from `scene.edit.begin` for the preview to draw in place of
    /// the armed scene, which is how a designer sees what it is laying out.
    /// What is armed is left as it is, and `scene` is ignored. An empty string
    /// goes back to the armed scene; so does applying or discarding the draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    /// The scene to arm. Null or omitted disarms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

/// What `preview.open` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewSocket {
    /// The Unix socket to connect to, absolute. Read it with `unixfdsrc` in
    /// GStreamer, or with the media contract's own reader.
    pub path: String,
    pub target: String,
    /// What is on the far end, so a client knows what to expect before it
    /// connects.
    pub transport: String,
}

/// `headend.profile.save` and `headend.profile.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileChange {
    /// The channels that take it, whose shows follow the change.
    pub channels: Vec<String>,
    pub id: String,
}

/// `headend.profile.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileRemoveRequest {
    pub id: String,
    /// The profile the channels that take this one move to. Left out, a
    /// profile some channel takes is not removed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_to: Option<String>,
}

/// `headend.profile.save`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileSaveRequest {
    pub profile: TranscodeProfile,
}

/// What `program.get` answers with, and what `program.take` returns so that no
/// follow up read is needed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgramState {
    /// Present while an ad break is armed or on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad: Option<AdStatus>,
    /// Sources the scene on air draws that this mixer does not have. The take
    /// went ahead without them and they draw nothing, so the slate or whatever
    /// sits under them shows through, until they are added back. Left out when
    /// every source is here.
    pub missing: Vec<String>,
    /// What is on air, in one name: the scene when a scene is, whatever it
    /// holds, else the source, and null for the slate. `program` is null
    /// under a scene of more than one item, so read this to say what is up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_air: Option<String>,
    /// The scene armed for the next `program.take` with no argument.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
    /// The previous source, which is what `program.revert` would take back to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
    /// Source on air, or null for the slate. A scene of one full canvas item
    /// reports that item's source here too, so anything written against this
    /// before scenes existed still reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// Programme pipeline running time, in milliseconds.
    pub running_time_ms: u64,
    /// The scene on air, when one was taken by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

/// `ext.programme`. `true`, `false`, or an object.
pub type ProgrammeExt = Value;

/// `prompter.get`, and the payload of `event/prompter.changed`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrompterState {
    /// When `position` was true, on the mixer's clock.
    pub at_ms: u64,
    /// Where the cue line sits, as a fraction of the screen's height from the
    /// top. The row at `position` is drawn on it. 0.1 to 0.9.
    pub cue: f64,
    /// The text size, as how many characters a row holds. Fewer is bigger.
    /// Every screen fits this many across its own width, so all of them break
    /// the rows in the same places. 12 to 80; 32 to start.
    pub line_chars: u32,
    /// Space left on each side, as a percentage of the screen's width. 0 to 30.
    pub margin: f64,
    pub markers: Vec<Marker>,
    /// Flip the text left to right, for a screen read through beam splitter
    /// glass. A screen may override it for itself.
    pub mirror: bool,
    /// The mixer's clock as this was written, so a screen can tell how far
    /// its own clock is from it.
    pub now_ms: u64,
    pub playing: bool,
    /// Where the prompter was at `at_ms`, in rows from the top. 2.5 is half
    /// way through the third row.
    pub position: f64,
    /// Moves on every change, so a screen can drop an answer older than the
    /// last event it applied.
    pub revision: u64,
    /// How many rows it makes at `line_chars`.
    pub rows: u32,
    /// The script on the prompter, or null when none is loaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    /// Rows a second. Negative scrolls back. It applies only while `playing`.
    pub speed: f64,
    /// Its title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// When its text last changed, in milliseconds since the Unix epoch. A
    /// screen asks `prompter.rows` again when this or `line_chars` moves.
    pub updated_ms: u64,
}

/// Where an encoder is pointed for one protocol.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PublishAddress {
    /// The whole address with `<key>` where the key goes.
    pub example: String,
    /// `rtmp`, `rtmps`, `srt` or `whip`.
    pub protocol: String,
    /// The address without the key: `srt://10.0.0.5:9000`.
    pub server: String,
}

/// One scene or one item.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub id: Id,
    /// A fractional key. Siblings sort by it; see `order.rs`.
    pub order: String,
    /// The scene this item is in, or the group item it is a child of. Absent
    /// for a scene, which hangs off the document itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<Id>,
}

/// The file a `file` destination writes: one per time the stream goes live.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordingFile {
    /// Bytes written so far.
    pub bytes: u64,
    /// How long it has been recording, or ran for once it has closed.
    pub duration_ms: u64,
    /// `sunday-service-main-20261009-103000.ts`.
    pub name: String,
    /// Whether it is still being written.
    pub open: bool,
    /// The whole path on the machine running the mixer.
    pub path: String,
}

/// One file the import would not take.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Refused {
    pub file: String,
    /// What to do about it.
    pub fix: String,
    /// What was wrong with it.
    pub reason: String,
}

/// One asset an import could not put back.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Relink {
    pub asset: Id,
    /// The items that draw it, by scene and item name, so the person fixing
    /// it knows what will be blank until they do.
    pub items: Vec<String>,
    /// The path the document asks for.
    pub path: String,
    /// Why it could not be used: missing, or a hash that does not match.
    pub reason: String,
}

/// `channel.destination.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RemoveDestinationRequest {
    /// The destination's id within the channel.
    pub destination: String,
    /// The channel.
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenameSceneRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub scene: String,
}

/// One thing a refused rendition could be instead, as a button.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenditionAdvice {
    /// Send this as the output's `rendition` to take the advice.
    pub request: RenditionRequest,
    /// "720p30 H.264 on h264-videotoolbox fits".
    pub text: String,
}

/// What an output asks for: a whole request, or a preset by id.
///
/// A request's `id` is replaced by the output's own id (a ladder's rungs get
/// `<output>-<rung>`), so a client may send any slug there.
pub type RenditionChoice = Value;

/// `event/rendition.plan`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenditionPlanEvent {
    pub plan: PlanView,
    pub scope: String,
}

/// One built in preset.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenditionPreset {
    /// Whether this machine can make it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// What the whole preset would cost here (every rung, the scaling and
    /// the sound), as the governor prices it on this machine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<Cost>,
    /// `platform`, `ladder`, `audio` or `copy`, for grouping in a menu.
    pub group: String,
    /// `youtube-1080p30`, `abr-ladder-4`.
    pub id: String,
    /// Every rung, top first, for a ladder preset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ladder: Option<Vec<RenditionRequest>>,
    /// The one rendition, or the top rung of a ladder.
    pub request: RenditionRequest,
    /// What the page shows: "YouTube 1080p30".
    pub title: String,
    /// Why not, when it cannot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What one output wants. A field left out means "whatever the source has",
/// so an empty request is a plain copy.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RenditionRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioWant>,
    /// How the bytes are wrapped on the way out. FLV when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container: Option<Container>,
    /// Slug, unique within the show or channel that asks. Left out, the
    /// output's own id is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Drop the audio altogether.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_audio: Option<bool>,
    /// Drop the video altogether (an audio only stream).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_video: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoWant>,
}

/// `scene.item.reorder`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReorderRequest {
    /// Put it in front of this one. With neither, it goes to the front.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// Put it behind this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    pub item: String,
    pub scene: String,
    /// A client's own sequence number, echoed on the patch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
}

/// The `[replay]` table. With no angles nothing is built.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplayConfig {
    /// The angles to record: source ids, and `programme` for the programme
    /// itself. Empty turns replay off.
    pub angles: Vec<String>,
    /// The bitrate a source angle is encoded at, in kbit/s. 0 or left out
    /// is the programme's own bitrate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<u32>,
    /// Seconds each angle keeps, 1 to 1800. 60 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
}

/// One event: a stretch of time between an in point and an out point, the
/// same stretch on every angle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplayEvent {
    /// The angle it was marked on, which playback starts from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    /// A slug the mixer gives it: `replay-1`, `replay-2`.
    pub id: String,
    /// The in point, in milliseconds of the mixer's clock.
    pub in_ms: u64,
    /// What the desk shows. The id until it is renamed.
    pub name: String,
    /// The out point. Absent while the event is still open (marked in and not
    /// out yet).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_ms: Option<u64>,
}

/// `replay.set`: change the angle or the speed of a replay that is playing,
/// from the frame it is on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplaySetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

/// `replay.get`: everything about replay on this mixer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplayStatus {
    pub angles: Vec<AngleStatus>,
    pub config: ReplayConfig,
    /// Every event, oldest first. An event whose stretch has left every ring
    /// is still listed until it is deleted, and plays nothing.
    pub events: Vec<ReplayEvent>,
    /// The mixer's clock now, in the same milliseconds as an event's points.
    pub now_ms: u64,
    /// Whether anything is being recorded.
    pub on: bool,
}

/// What `project.import` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    pub changes: Vec<Change>,
    pub dry_run: bool,
    /// What was tried and refused, each with the reason.
    pub failed: Vec<String>,
    pub name: String,
    /// Settings written to the file that take effect on the next start.
    pub needs_restart: Vec<String>,
    /// The page part of the file, for the page to put back.
    pub page: Value,
    /// What a person still has to do: a key to give again, a clip to copy.
    pub waiting: Vec<String>,
    pub written_by: String,
}

/// One plugin the collection needs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requirement {
    /// The plugin name, `ograf`.
    pub plugin: String,
    /// The provide ids used, `ograf/lower-third`, so a reader can see what the
    /// collection actually asks the plugin for.
    pub provides: Vec<String>,
    /// A semver range, `^0.2.0`, or `*` when the exporter had no version to
    /// name because the plugin was not installed where the export ran.
    pub versions: String,
}

pub type ResponseFormat = String;
/// The values api_level 1 knows for [`ResponseFormat`].
pub const RESPONSE_FORMAT_VALUES: &[&str] = &["concise", "detailed"];

/// `core.restart`: what happened.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestartAnswer {
    pub how: RestartHow,
    /// One sentence for a person: what happens now, or how to restart it.
    pub message: String,
    /// True when the core is on its way out and will be started again. False
    /// when nothing would start it again, in which case it keeps running.
    pub restarting: bool,
}

/// How a core that exits gets started again.
pub type RestartHow = String;
/// The values api_level 1 knows for [`RestartHow`].
pub const RESTART_HOW_VALUES: &[&str] = &["supervised", "none"];

/// `core.info.restart`: can this core be restarted from a client.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestartInfo {
    pub how: RestartHow,
    /// True when `core.restart` will bring the core back by itself.
    pub possible: bool,
}

/// `event/resync`: the client fell behind and the stream has a hole in it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Resync {
    /// How many events were dropped.
    pub dropped: u64,
    /// The last sequence number the client is known to have. Everything after
    /// it was dropped; re-subscribe for a fresh snapshot.
    pub from_seq: u64,
}

/// How the programme goes back to a source that came back.
pub type ReturnMode = String;
/// The values api_level 1 knows for [`ReturnMode`].
pub const RETURN_MODE_VALUES: &[&str] = &["auto", "manual"];

/// What an account may do. The same ladder as a token's scopes, in the words
/// a person picking one for a colleague would use.
pub type Role = String;
/// The values api_level 1 knows for [`Role`].
pub const ROLE_VALUES: &[&str] = &["view", "operate", "admin"];

/// One row of a script.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    /// The line it came from, counting from 0.
    pub line: u32,
    /// True for the rows of a marker line, drawn as a heading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<bool>,
    /// The words, with any asterisks still in them.
    pub text: String,
}

/// `prompter.rows`: the script on the prompter, broken into rows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RowsAnswer {
    /// The width the rows were made at.
    pub line_chars: u32,
    pub rows: Vec<Row>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    pub updated_ms: u64,
}

/// The RTMP port every channel shares.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RtmpInfo {
    /// Whether the listener is running. False until the ingest plugin is
    /// installed and enabled.
    pub listening: bool,
    pub port: u16,
    /// Why not, and what to do, when it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// `rtmp://<address>:<port>` for each address this machine has.
    pub urls: Vec<String>,
}

/// RTMPS for one channel: off, or on at a port.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rtmps {
    pub enabled: bool,
    /// The port it listens on while enabled. 443 is offered first.
    pub port: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveRequest {
    /// The new preset's name. A slug: lower case letters, digits and hyphens.
    pub name: String,
    /// Where to write it. Defaults to `~/.godwinmix/presets/<name>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out: Option<String>,
}

/// `replay.save`: write an event, or the whole buffer of one angle, to an
/// MP4 in the media folder without encoding it again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveRequest2 {
    /// The angle to save. The event's own, then `programme` if it is
    /// recorded, then the first angle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<String>,
    /// The event to save. The whole buffer when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// The file's name, without a folder. Made from the time when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// What `replay.save` answers with once the file is written.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveStatus {
    pub angle: String,
    pub bytes: u64,
    pub duration_ms: u64,
    /// The file, as the media library names it: `Replays/<name>.mp4`.
    pub name: String,
    /// Its absolute path on the mixer's machine.
    pub path: String,
}

/// `headend.scan`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScanRequest {
    /// The card to join a multicast group on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    /// The feed: `udp://@239.0.0.1:5000`, `rtp://@239.0.0.1:5000`, a
    /// unicast `udp://0.0.0.0:5000`, or any other MPEG-TS input a channel
    /// takes.
    pub uri: String,
    /// The longest to listen, in milliseconds, 2000 to 20000. Left out: 8000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u32>,
}

/// `headend.scan`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScanResult {
    /// Set when nothing was read: what the input said, and what to check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// How long it listened.
    pub listened_ms: u64,
    pub programs: Vec<ScannedProgram>,
    pub uri: String,
}

/// One program of the multiplex.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScannedProgram {
    /// The channel that already takes this program from this feed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kbps: Option<u32>,
    /// From the SDT, when the feed sends one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub number: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Scrambled packets seen: a program whose key is missing here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scrambled: Option<bool>,
    /// What the PMT lists, in its order: `h264`, `aac`, `teletext`.
    pub streams: Vec<String>,
    /// The video and sound tracks with what their frames said in the time
    /// listened. Empty when the program sent no frame in that time.
    pub tracks: Vec<ScannedTrack>,
}

/// One elementary stream of a program, as its PMT names it and its frames
/// show it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScannedTrack {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u32>,
    /// `h264`, `mpeg2`, `aac`, `ac3`.
    pub codec: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The picture is sent as fields (1080i, 480i).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interlaced: Option<bool>,
    /// `video` or `audio`.
    pub kind: String,
    /// ISO 639 code from the PMT, `eng`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `scene.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneListing {
    pub scenes: Vec<SceneSummary>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneRemoved {
    pub removed: String,
}

/// Anything that names one scene.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneRequest {
    /// The scene's name or its id.
    pub scene: String,
}

/// What `scene.list` answers with per scene.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneSummary {
    /// True for the armed scene, which is the preview.
    pub armed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub id: Id,
    /// How many items, groups counted with their children.
    pub items: i64,
    pub name: String,
    /// Every source the scene draws, so a picker can grey out one whose
    /// sources are missing without reading the whole document.
    pub sources: Vec<String>,
}

/// One scene as a command answers with it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneView {
    pub canvas: Canvas,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// What `scene.validate` would say about it, so a client shows a warning
    /// without asking again.
    pub findings: Vec<Finding>,
    /// Where each item actually lands, after groups are flattened and
    /// references resolved. Bottom of the stack first, which is the order the
    /// compositor takes them in.
    pub geometry: Vec<Geometry>,
    pub id: Id,
    pub name: String,
    /// The scene's own record and one per item, parents before children.
    pub records: Vec<Record>,
}

/// What a token may reach. Ordered: `admin` implies `operate` implies `read`.
///
/// `Plugin` is the exception and sits below the ladder on purpose. It is what
/// a plugin's own per instance token carries, and it grants exactly one thing:
/// calling that plugin's own tools. It implies no reading and no operating, so
/// a plugin that tries `program.take` is refused with -32002, which is what 04
/// section 8 asks for. Which plugin a token belongs to is `Token::plugin`,
/// beside the scope rather than inside it, so `Scope` stays `Copy` and the
/// method table stays a table of constants.
pub type Scope = String;
/// The values api_level 1 knows for [`Scope`].
pub const SCOPE_VALUES: &[&str] = &["plugin", "read", "operate", "admin"];

/// One script, as `prompter.script.get` and `prompter.script.save` answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Script {
    /// A slug: `evening-news`.
    pub id: String,
    /// Plain text. A line starting with `#` is a marker, `*word*` is drawn in
    /// italics and `**word**` in bold.
    pub text: String,
    pub title: String,
    /// When it was last saved, in milliseconds since the Unix epoch.
    pub updated_ms: u64,
}

/// `event/prompter.script.changed`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptChanged {
    pub id: String,
    /// True when the script was removed.
    pub removed: bool,
    pub updated_ms: u64,
}

/// `prompter.script.get` and `prompter.script.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptIdRequest {
    pub id: String,
}

/// `prompter.script.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptList {
    /// The one on the prompter now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// Every script, by id.
    pub scripts: Vec<ScriptSummary>,
}

/// `prompter.script.save`: make a script, or replace one with the same id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptSaveRequest {
    /// A slug. Made from the title when left out: "Evening news" is
    /// `evening-news`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The words. A line starting with `#` is a marker.
    pub text: String,
    pub title: String,
}

/// One script in `prompter.script.list`, without its text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptSummary {
    pub bytes: u32,
    pub id: String,
    /// Lines as written, blank ones included.
    pub lines: u32,
    /// The names of its markers, in order.
    pub markers: Vec<String>,
    pub title: String,
    pub updated_ms: u64,
}

/// `plugin.search`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchRequest {
    /// A word to look for in a plugin's name, description or kind. Empty
    /// lists everything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
}

/// One plugin a marketplace lists.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchResult {
    pub description: String,
    /// Whether it is already on this mixer.
    pub installed: bool,
    pub kinds: Vec<String>,
    pub marketplace: String,
    pub name: String,
    /// What to pass to `plugin.add`.
    pub source: String,
    /// custom, bronze, silver or gold. 06 section 4.
    pub tier: String,
    /// The newest listed version this core's api range can run.
    pub version: String,
}

/// What `plugin.search` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchResults {
    /// The marketplaces that were searched.
    pub marketplaces: Vec<String>,
    pub results: Vec<SearchResult>,
}

/// `source.seek`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeekParams {
    /// Source id.
    pub id: String,
    /// Milliseconds from the start of the clip. Off either end is clamped
    /// rather than refused, so a scrubber flicked past the end lands there.
    pub position_ms: f64,
}

/// `prompter.seek`: exactly one of these.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeekRequest {
    /// Move this many rows on, or back when negative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<f64>,
    /// A fraction of the way through: 0 is the top, 1 the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fraction: Option<f64>,
    /// A marker by name, or by its number counting from 1 as a string ("2").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<String>,
    /// A row, from 0. 2.5 is half way through the third row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<f64>,
    /// Move this many markers on (1 is the next, -1 the one before). From
    /// inside a section, -1 goes to the start of that section.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<i32>,
}

/// `audio.send.set`: how much of one source goes to one bus.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SendSetRequest {
    pub bus: String,
    /// 0.0 takes the source off the bus, 1.0 is unity, up to 10.0.
    pub level: f64,
    pub source: String,
}

/// One signed in browser or device.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionInfo {
    /// The address it signed in from, as the mixer saw it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// When it signed in, RFC 3339 in UTC.
    pub created: String,
    /// True for the session that made this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<bool>,
    /// The browser's own description of itself, shortened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// When it stops working unless the person signs in again.
    pub expires: String,
    /// A short id for this session, to end it with `user.sign_out`. Never the
    /// secret.
    pub id: String,
    /// When this mixer last saw it, since the mixer started. Absent when it
    /// has not been seen since then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
    pub user: String,
}

/// `user.sessions`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionList {
    pub sessions: Vec<SessionInfo>,
}

/// `core.session_log`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionLogRequest {
    /// How far back to read, in seconds. An hour by default, a day at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secs: Option<u64>,
}

/// `channel.destination.set`. Change one destination, naming only what moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetDestinationRequest {
    /// The destination's id within the channel.
    pub destination: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The channel.
    pub id: String,
    /// A new stream key. Left out keeps the one it has; an empty string
    /// clears it, where the platform allows none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// For a watch link: the LL-HLS part length, 100 to 333 ms and at most
    /// half a segment. 0 takes parts off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_ms: Option<u32>,
    /// A new rendition. Left out keeps the one it has; `null` or
    /// `{"preset": "copy"}` goes back to sending the stream as it arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    /// For a watch link: the ways it offers viewers, any of `fast`,
    /// `webrtc`, `llhls` and `hls`. `hls` is always offered. The other
    /// settings on the link's address stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ways: Option<Vec<String>>,
}

/// `filter.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetFilterRequest {
    pub id: String,
    /// The settings to apply. Only the keys named are changed.
    pub params: BTreeMap<String, Value>,
}

/// `scene.item.set`: a state assignment. Only the keys named move.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetItemRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    /// How long to take getting there, in milliseconds. 0 is a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// `linear` or `ease`. Only meaningful with a duration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub easing: Option<String>,
    pub item: String,
    /// Any of `name`, `transform`, `crop`, `opacity`, `blend`, `visible`,
    /// `locked`, `audio`, `content`, `enter`, `exit`. A key left out is left
    /// alone. `enter` and `exit` are `{type, edge, duration_ms, easing,
    /// on_take}` (type: cut, fade, slide, zoom, wipe), or null to clear one;
    /// an item hidden or shown on air plays them.
    pub props: BTreeMap<String, Value>,
    pub scene: String,
    /// A client's own sequence number, echoed on the patch so a drag can
    /// discard the echoes of moves it has already drawn past.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
}

/// `source.on_loss.set`: only what is named changes. A source with no rule
/// yet needs `backup`; every other field has a default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetOnLossRequest {
    /// Seconds to hold the last frame before switching. 3 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_secs: Option<f64>,
    /// The source to show instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    /// How long the transition runs. 0 is a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The source that may go down.
    pub id: String,
    /// `auto` or `manual`.
    #[serde(rename = "return")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#return: Option<ReturnMode>,
    /// With `return = "auto"`, how long the source stays live before it goes
    /// back. 5 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_after_secs: Option<f64>,
    /// Any transition a take can name, or `cut`. `fade` by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
}

/// `output.set`. Change one destination in place, naming only what moves.
///
/// The id picks the output and is never changed by this; renaming one is a
/// remove and an add, because the id is what alerts, hooks and the runtime
/// store call it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetOutputRequest {
    /// The destination to change.
    pub id: String,
    /// "own" or "cdn", as `output.add`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    /// Seconds of encoded data to hold before the muxer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_secs: Option<f64>,
    /// A new rendition, as `output.add` takes it. `null` puts the output
    /// back on the programme's own encode; left out keeps what it has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<BTreeMap<String, Value>>,
    /// The whole new address, stream key and all. Write only: no method ever
    /// reads it back, so leaving it out keeps the address already in force
    /// and a client can offer "change the buffer" without holding the key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Anything this build does not know a name for.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// `plugin.settings.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetSettingsRequest {
    pub id: String,
    /// Only the keys named are changed.
    pub settings: BTreeMap<String, Value>,
}

/// `source.set`: a full state assignment for one source.
///
/// Every field is optional and only what is named moves, which is how every
/// other setter in this protocol works. The one that matters here is `place`:
/// it moves a running source between the core, a sidecar and a node.
///
/// Unknown fields are refused rather than dropped. Serde's default is to
/// ignore what it does not recognise, and a setter that answers 200 to a field
/// it threw away is indistinguishable from one that saved it: the first party
/// drawer sent `uri` here for months and told the operator it was saved.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetSourceRequest {
    /// The colour the UI and the tally show it in. On the scene document,
    /// like the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Source id. `source` is accepted too, which is what the scene side of
    /// this method has always been called with.
    pub id: String,
    /// The latency budget in milliseconds, answered on the LATENCY query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u32>,
    /// What to call it in the UI. Kept on the scene document, so every
    /// client, the tally and an agent read the same name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Params for the source's own kind. Merged over what it has, the way a
    /// JSON merge patch is: a table is merged key by key, and `null` removes
    /// a key. `{"fields": {"headline": "x"}}` changes one field of a graphic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BTreeMap<String, Value>>,
    /// Where it runs: `core`, `in-process`, `sidecar` or `node:<name>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
    /// How a remote source's media travels: `rtp`, `srt` or `whip`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<BridgeTransport>,
}

/// The pictures and settings of a virtual set.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetSpec {
    /// The plate behind the presenter.
    pub background: String,
    /// A desk or a frame in front of the presenter, transparent elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground: Option<String>,
    /// The layout. Default `virtual-set`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// The layout's settings: `presenter_scale` (0.3 to 1), `presenter_x`
    /// (0 to 1), `screen` (green, blue, none).
    pub settings: BTreeMap<String, Value>,
}

/// What a setup did, or would do.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub applied: bool,
    /// The MCP entry, for a client nothing is written for.
    pub entry: Value,
    pub name: String,
    pub notes: Vec<String>,
    /// A first thing to ask it.
    pub prompt: String,
    pub scope: SetupScope,
    /// How to start the tool afterwards.
    pub start: String,
    pub tool: AgentTool,
    pub writes: Vec<FileWrite>,
}

/// `agent.setup`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupRequest {
    /// The project folder, for `scope: project`. An absolute path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<String>,
    /// Answer every file it would write, and write nothing. The dispatcher
    /// reads it too, as it does on every destructive method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Environment for `godwinmix mcp`, such as GODWINMIX_URL for a mixer
    /// that is not the desktop app's. Written into the tool's config as given.
    pub env: BTreeMap<String, Value>,
    /// `user` (the default) writes into the home folder, `project` into `dir`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<SetupScope>,
    /// claude, opencode, pi, codex, gemini, cursor, vscode or other.
    pub tool: AgentTool,
}

/// `setup.start` and `setup.get`: one piece by name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupRequest2 {
    /// `web`, or a first party plugin's name such as `camera`.
    pub piece: String,
}

/// For the user, in their home folder, or for one project folder.
pub type SetupScope = String;
/// The values api_level 1 knows for [`SetupScope`].
pub const SETUP_SCOPE_VALUES: &[&str] = &["user", "project"];

/// Where a piece stands.
pub type SetupState = String;
/// The values api_level 1 knows for [`SetupState`].
pub const SETUP_STATE_VALUES: &[&str] = &["ready", "missing", "running", "failed", "unavailable"];

/// One piece that lives outside the mixer's own program.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupStatus {
    /// The button that moves it on, when there is one: try again, or a
    /// command to copy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ErrorAction>,
    /// For a developer: where it looked, what it ran, where the log is.
    pub detail: Value,
    /// One or two plain sentences: what is happening and what comes next.
    pub message: String,
    /// `web` for the browser renderer, otherwise the plugin's name.
    pub piece: String,
    /// 0 to 1 while a download says how far it has got.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
    pub state: SetupState,
    /// What it gives a person, in their words: "Web pages", "Cameras".
    pub title: String,
}

/// How much the reader should care.
pub type Severity = String;
/// The values api_level 1 knows for [`Severity`].
pub const SEVERITY_VALUES: &[&str] = &["error", "warning", "info"];

pub type Severity2 = String;
/// The values api_level 1 knows for [`Severity2`].
pub const SEVERITY2_VALUES: &[&str] = &["critical", "info", "warning", "error"];

/// Import a file into a new pad, or replace the file of a pad of that name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxImportRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The pad's slug. Made from the label or the file name when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A path on the mixer's machine, or a file name in the media library.
    pub path: String,
}

/// What `sfx.list` answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxList {
    /// The file types `sfx.import` takes.
    pub formats: Vec<String>,
    pub pads: Vec<SfxPad>,
    pub playing: Vec<SfxPlaying>,
}

/// One pad by name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxNameRequest {
    pub name: String,
}

/// One pad.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxPad {
    /// The audio bus it plays into. Left out, it plays into the programme mix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    /// How long the file plays, once it has been read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The file in the library's `sfx/` folder.
    pub file: String,
    /// Gain in dB, -60 to 12. 0 plays the file as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
    /// A key the UI fires it with, as a `KeyboardEvent.key` name: `F5`, `1`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    /// What the button says.
    pub label: String,
    /// A slug: `applause`, `door-bell`.
    pub name: String,
}

/// What `sfx.import` and `sfx.set` answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxPadReply {
    pub pad: SfxPad,
}

/// Fire a pad once.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxPlayRequest {
    /// Play into this bus this time instead of the pad's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    /// Gain in dB for this play instead of the pad's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
    pub name: String,
}

/// One pad that is playing now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxPlaying {
    /// The bus it plays into, or none for the programme mix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    pub duration_ms: u64,
    /// This one play: the pad's name and a count, `applause-3`.
    pub id: String,
    pub pad: String,
}

/// Change a pad in place. Only what is named moves; an empty `bus` or
/// `hotkey` clears it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub name: String,
}

/// Stop plays. With neither field, every pad that is playing stops.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxStopRequest {
    /// One play, by the id `sfx.play` answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Every play of this pad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// What `sfx.stop` answers: the ids of the plays that were cut.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SfxStopped {
    pub stopped: Vec<String>,
}

/// One thing the governor stopped or slowed, and why.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShedNote {
    /// "the 360p30 H.264 rendition for hls-main".
    pub what: String,
    /// The alert text.
    pub why: String,
}

/// One show, as `show.list` and `event/show.changed` carry it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Show {
    /// The alarms a person set for it, when they set any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarms: Option<AlarmSettings>,
    /// Closed from its tab: the page leaves it out of the tab row until
    /// `show.open`. Nothing of it is deleted. A show closed with
    /// `keep_running` is still running, and its `state` says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// true: scenes, transitions and a programme encode, in a process of
    /// its own. false: one input straight to its outputs, in the shared
    /// direct host, with no compositor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compositing: Option<bool>,
    /// Its process's CPU, in thousandths of one core, measured between two
    /// reads of `show.list`. Zero on the first read and while it is stopped.
    pub cpu_millicores: u32,
    /// Why it is not running, when it is not and a person did not ask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<Health>,
    /// A slug: `main`, `second-room`.
    pub id: String,
    /// What it takes in. A show that composites makes it its one source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputSpec>,
    /// Its process's resident memory, in MiB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_mib: Option<u64>,
    pub name: String,
    /// The scene, or the source, on its programme. None while it shows the
    /// slate or is not running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_air: Option<String>,
    /// The outputs of a show without compositing. A show that composites
    /// keeps its outputs inside it, under `output.*` with `?show=<id>`.
    pub outputs: Vec<Destination>,
    /// What its outputs are sending, summed, in kilobits a second.
    pub programme_kbps: u64,
    /// How many times the station has started it again after it died.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarts: Option<u32>,
    pub state: ShowState,
}

/// One show of `show.add_many`: what `show.add` takes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowAdd {
    /// Left out: true, a show with scenes and a programme, as before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compositing: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<ShowFrom>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputSpec>,
    pub name: String,
    pub outputs: Vec<ShowOutputSpec>,
}

/// `show.add_many`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowAddManyRequest {
    /// Left out: true. Says what would be made and what it would cost,
    /// and makes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    pub shows: Vec<ShowAdd>,
}

/// `show.add_many`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowAddManyResult {
    /// The ids made, or that would be made on a dry run.
    pub added: Vec<String>,
    pub dry_run: bool,
    pub plan: BulkPlan,
    pub refused: Vec<ShowRefused>,
}

/// `show.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowAddRequest {
    /// Left out: true, a show with scenes and a programme, as before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compositing: Option<bool>,
    /// `"empty"` (the default), the id of a show to copy, or
    /// `{project: <file>}`. A copy takes the show's settings, sources and
    /// scenes, and leaves its outputs behind so nothing goes out twice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<ShowFrom>,
    /// What it takes in. Needed by a show without compositing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputSpec>,
    /// What a person calls it. The id is made from it.
    pub name: String,
    /// Where a show without compositing sends its input.
    pub outputs: Vec<ShowOutputSpec>,
}

/// `event/show.changed`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowChanged {
    pub show: Show,
}

/// `show.close`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowCloseRequest {
    pub id: String,
    /// true: it leaves the tab row and carries on, on air and sending, the
    /// way the desktop app keeps running in the background. Left out or
    /// false: it stops as well, and stays stopped across a restart of the
    /// station until `show.open`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_running: Option<bool>,
}

/// What a new show starts from.
pub type ShowFrom = Value;

/// `event/show.health`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowHealthEvent {
    pub health: Health,
    pub id: String,
}

/// `show.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowList {
    /// The show a client reaches when it names none: the first one, which is
    /// the one the station was started with.
    pub current: String,
    pub shows: Vec<Show>,
}

/// `show.output.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowOutputAddRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The show. `show` is taken as another name for it.
    pub id: String,
    /// Write only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The new output's own id, a slug. Made from the label when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<HlsOutputParams>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// `show.output.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowOutputRemoveRequest {
    /// The show. `show` is taken as another name for it.
    pub id: String,
    pub output: String,
}

/// `show.output.set`. Names only what moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowOutputSetRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// The show. `show` is taken as another name for it.
    pub id: String,
    /// A new key. Left out keeps the one it has.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The output's id.
    pub output: String,
    /// Replaces them all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<HlsOutputParams>,
    /// Left out keeps what it has; `null` or `{"preset": "copy"}` goes back
    /// to a copy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// An output as it is given to a show without compositing: an address, or
/// a platform and a key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowOutputSpec {
    /// On by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// A slug, unique within the show. Made from the label when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A platform's stream key. Write only: no method reads it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// For an `hls://` output only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<HlsOutputParams>,
    /// youtube, facebook, twitch, custom or srt. Left out: custom, which
    /// takes a whole address in `uri`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// Left out: a copy of the input's own bytes, repackaged. Otherwise a
    /// rendition request or `{"preset": "youtube-720p30"}`, planned and
    /// admitted by the governor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
    /// The whole address: `srt://10.0.0.9:9000`, `rtmp://host/app/key`,
    /// `udp://239.2.2.2:5000`, `hls://viewers`. For a platform, its ingest
    /// server when it is not the platform's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// A show of `show.add_many` that was not made, and why.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowRefused {
    pub data: Value,
    /// Its place in `shows`, from 0.
    pub index: i64,
    pub name: String,
    pub why: String,
}

/// `show.remove_many`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowRemoveManyRequest {
    pub ids: Vec<String>,
}

/// `show.remove_many`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowRemoveManyResult {
    /// Ids that were not removed, each with why.
    pub refused: Vec<ShowRefused>,
    pub removed: Vec<String>,
}

/// `show.remove`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowRemoved {
    pub removed: String,
}

/// `event/show.removed`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowRemovedEvent {
    pub id: String,
}

/// `show.rename`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowRenameRequest {
    pub id: String,
    pub name: String,
}

/// `show.set`. Names only what moves.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowSetRequest {
    /// Alarm settings; the fields named move, the rest stay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarms: Option<AlarmSettings>,
    /// true starts a show process whose one source is the input and moves
    /// the outputs to it; false goes back to a show without compositing,
    /// when it has one source and no scenes in use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compositing: Option<bool>,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// `show.set`'s answer: the show, and what a switch of compositing did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowSetResult {
    /// The alarms a person set for it, when they set any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarms: Option<AlarmSettings>,
    /// Closed from its tab: the page leaves it out of the tab row until
    /// `show.open`. Nothing of it is deleted. A show closed with
    /// `keep_running` is still running, and its `state` says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
    /// true: scenes, transitions and a programme encode, in a process of
    /// its own. false: one input straight to its outputs, in the shared
    /// direct host, with no compositor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compositing: Option<bool>,
    /// Its process's CPU, in thousandths of one core, measured between two
    /// reads of `show.list`. Zero on the first read and while it is stopped.
    pub cpu_millicores: u32,
    /// Why it is not running, when it is not and a person did not ask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health: Option<Health>,
    /// A slug: `main`, `second-room`.
    pub id: String,
    /// What it takes in. A show that composites makes it its one source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputSpec>,
    /// Its process's resident memory, in MiB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_mib: Option<u64>,
    pub name: String,
    /// The scene, or the source, on its programme. None while it shows the
    /// slate or is not running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_air: Option<String>,
    /// The outputs of a show without compositing. A show that composites
    /// keeps its outputs inside it, under `output.*` with `?show=<id>`.
    pub outputs: Vec<Destination>,
    /// What its outputs are sending, summed, in kilobits a second.
    pub programme_kbps: u64,
    /// How many times the station has started it again after it died.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarts: Option<u32>,
    pub state: ShowState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch: Option<SwitchReport>,
}

/// Where a show is in its life.
pub type ShowState = String;
/// The values api_level 1 knows for [`ShowState`].
pub const SHOW_STATE_VALUES: &[&str] = &["starting", "running", "stopped", "failed"];

/// One show's numbers, as `show.stats` answers them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowStats {
    /// What the show costs the machine, thousandths of a core: for a show
    /// that mixes, its process as last measured; for a direct show, its
    /// outputs' encodes summed. Left out while nothing has measured it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_millicores: Option<u32>,
    pub health: Health,
    pub id: String,
    /// None for a show with no input, or before the host has counted any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<InputStats>,
    pub outputs: Vec<OutputStats>,
    /// `mix`, `transcode` or `copy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<ShowWork>,
}

/// `show.stats`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowStatsList {
    pub shows: Vec<ShowStats>,
}

/// `show.stats`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowStatsRequest {
    /// Of `health`, `input` and `outputs`. Left out: all three.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
    /// Left out: every show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<String>>,
}

/// What a show does to make its outputs, which is what its load pays for.
pub type ShowWork = String;
/// The values api_level 1 knows for [`ShowWork`].
pub const SHOW_WORK_VALUES: &[&str] = &["mix", "transcode", "copy"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SignRequest {
    /// An address the link opens from and from nowhere else, for a link meant
    /// for one viewer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// The HLS output, by id.
    pub output: String,
    /// How long the link works, in seconds: 3600 when left out, at most
    /// 2592000 (thirty days).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_secs: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SignedLink {
    /// When it stops working, in Unix seconds.
    pub expires: u64,
    /// The multivariant playlist's path with the signed query on it. Put the
    /// page's origin in front of it for a link.
    pub master_url_path: String,
}

/// `user.sign_out`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SignedOut {
    pub sessions_ended: i64,
}

/// `event/snapshot`: the full state, and where in the stream it sits.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snapshot {
    pub seq: u64,
    pub state: MixerStatus,
}

/// `snapshot.get` on `/rpc` and through MCP. The REST route serves the same
/// bytes raw, because an `<img>` tag cannot read base64 out of JSON.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SnapshotRequest {
    /// Permit a width above the `[snapshot] max_width` ceiling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_large: Option<bool>,
    /// Ignore the per client rate limit for this one request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    /// "sheet", "program", or a source id. A `.jpg` on the end is accepted.
    pub id: String,
    /// This many pixels across, keeping the aspect. Never enlarges. The
    /// programme is taken from itself, up to the canvas's width; a source is
    /// cut from its multiview cell, which is held wider for the request up to
    /// a 1920 wide mosaic. Omit for the `[snapshot] default_width` of 320,
    /// which is enough to see who is in shot; `width: 0` for the cell's own
    /// size, or the canvas's for the programme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// The shape a source's picture is shown at.
pub type SourceAspect = String;
/// The values api_level 1 knows for [`SourceAspect`].
pub const SOURCE_ASPECT_VALUES: &[&str] = &["auto", "16:9", "4:3"];

/// What a source's audio controls read back as, which is what the audio
/// endpoint answers with.
///
/// Wider than `SourceAudio` because the fader and the mute apply to every
/// source, while the page and media balance belongs only to a superimposed one.
/// Every number here is read off the elements after the request landed, so a
/// request whose gain was clamped answers with the gain that took effect.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceAudioState {
    pub gain: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<Vec<f64>>,
    pub muted: bool,
    /// Absent on anything but a superimposed source, which is the only kind
    /// with separate sounds to balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<f64>,
}

/// A source's name, colour and tray folder, as this collection has them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceMeta {
    /// Free text so a client can use whatever it draws with. Absent means the
    /// client picks one by kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// A tray folder: a tag on the source, purely for finding things. Not a
    /// scene group, which is a thing on the canvas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// A source the import found and did not add, and why.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceNotAdded {
    pub id: String,
    /// The plugin that plays it, when that is what is missing, so a page can
    /// offer to install it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    pub reason: String,
}

/// Where a seekable source has got to, which is what the seek endpoint answers
/// with.
///
/// Both numbers are read back off the pipeline after the seek has landed, not
/// taken from the request. A seek snaps to a key unit, so the frame an operator
/// asked for and the frame they got are rarely the same millisecond, and a
/// scrubber drawn from the request would sit a little away from the picture.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourcePositionState {
    /// Absent while the demuxer has not worked the duration out yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    pub position_ms: u64,
}

/// One line of the report: an OBS source and what happened to it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceReport {
    pub obs_name: String,
    /// The OBS plugin type, for example `ffmpeg_source`.
    pub obs_type: String,
    /// How many items in the collection use it.
    pub placements: i64,
}

pub type SourceState = String;
/// The values api_level 1 knows for [`SourceState`].
pub const SOURCE_STATE_VALUES: &[&str] = &["connecting", "live", "stalled", "failed"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceStatus {
    /// Same for audio. `None` here while `has_audio` is true means the source
    /// advertised an audio track that never produced a decoded sample.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_idle_ms: Option<u64>,
    /// Where it stands with that backup: ready, lost, on the backup, or back
    /// and returning. Present whenever `on_loss` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<BackupState>,
    /// Index into the multiview grid, or None while the source has no cell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The operator's fader for this source, 0.0 silent through 1.0 unity to a
    /// ceiling of 10.0. Read back off the volume element rather than remembered,
    /// so what the UI shows is what the pipeline is doing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gain: Option<f64>,
    pub has_audio: bool,
    pub has_video: bool,
    pub id: String,
    /// Muted by the operator. Held apart from the fader so that unmuting returns
    /// the source to where it was rather than to unity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    pub name: String,
    /// What to show when this source goes down, when it has a backup.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_loss: Option<OnLoss>,
    /// Where this source has got to, and how long it runs, in milliseconds.
    /// `None` on anything not seekable, and on a seekable source whose duration
    /// the demuxer has not worked out yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_ms: Option<u64>,
    /// True when this source can be scrubbed. A file can be. A camera, an RTMP
    /// feed or a page cannot, and asking one to is a mistake worth refusing
    /// rather than quietly doing nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seekable: Option<bool>,
    pub state: SourceState,
    pub uri: String,
    /// Milliseconds since the last video buffer, or None if none has arrived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_idle_ms: Option<u64>,
    /// Anything this build does not know a name for.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// `prompter.speed`: one of `speed` or `by`.
///
/// Shaped for something that follows the speaker as well as for a person: a
/// plugin listening to the voice sends `speed` as often as it likes, and the
/// screens follow without a jump, since the position carries on from where it
/// was at the moment of the change.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpeedRequest {
    /// Add this to the speed it has: what a key or a Stream Deck button sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<f64>,
    /// Rows a second, -20 to 20. Negative scrolls back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatsListing {
    pub instances: Vec<InstanceRecord>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamAudio {
    pub channels: u32,
    pub codec: String,
    pub kbps: u32,
    pub sample_rate: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamVideo {
    pub codec: String,
    pub fps: f64,
    pub height: u32,
    pub kbps: u32,
    /// How far apart the encoder's keyframes are, the longest of the last
    /// few gaps, once two have arrived. A new WebRTC viewer and an HLS
    /// segment wait for the next keyframe, so 1000 is best for low delay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyframe_ms: Option<u32>,
    pub width: u32,
}

/// `core.subscribe`: which events, and which expensive streams.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscribeRequest {
    /// Event name patterns, matched against the part after `event/`. `*`
    /// matches one or more characters: "program.*" matches `event/program.took`.
    /// An empty list subscribes to everything.
    pub events: Vec<String>,
    /// The expensive streams this client wants. Nothing here runs unless a
    /// client asks for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<Ext>,
    /// Which show this connection follows, on a station running several. The
    /// station opens the connection to that show from here on. Omitted means
    /// the show the URL named with `?show=`, or the first show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show: Option<String>,
}

/// What `core.subscribe` answers with, before the snapshot arrives.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubscribeResult {
    /// Who this connection is: the `source_client` its scene patches carry,
    /// and its id in presence.list. `<token id>.<name>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// The event patterns now in force.
    pub events: Vec<String>,
    /// `ext` keys this build ignored. Empty on a build that knows them all.
    pub ignored_ext: Vec<String>,
    /// The sequence number the snapshot that follows is current as of.
    pub seq: u64,
}

/// What a switch of compositing did, in `show.set`'s answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SwitchReport {
    /// What the show does now.
    pub compositing: bool,
    /// From the moment the outputs stopped where they were to the moment
    /// every one of them was live again where they went. None when they
    /// were not all live within the wait, or there were none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap_ms: Option<u64>,
    /// What a person should know: an output that was still connecting when
    /// the answer was sent, and so on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The outputs that moved.
    pub outputs: Vec<String>,
}

/// One take, as `program.history` reports it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TakeRecord {
    /// Programme running time the cut landed on.
    pub at_running_time_ms: u64,
    /// Token id that asked for it, or "core" when the mixer did it itself.
    pub by: String,
    /// Event sequence number the take was published under.
    pub seq: u64,
    /// What went on air. Null is the slate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// `program.take`: put a source on programme.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TakeRequest {
    /// Programme running time to land the cut on, in milliseconds. Omit for
    /// immediate. Read the current running time from `core.info` or a status
    /// snapshot first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_running_time_ms: Option<u64>,
    /// The scene to take, by name or by id. `source` wins when both are
    /// given; with neither, the armed scene goes on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    /// Id of the source to put on air.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// "fade", or {type, duration_ms, params}. Absent is a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<Transition>,
}

/// `guest.talkback.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TalkbackRequest {
    /// The guest to talk to. Left out, every guest that is live or joining.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest: Option<String>,
    /// Hold talkback (true) or let it go (false).
    pub on: bool,
    /// Another input to talk with, such as a microphone on the mixer. It is
    /// muted on the programme from then on, for as long as it is the
    /// talkback source. Left out, the source stays what it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Talkback as it stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TalkbackState {
    /// The guests it is held into now.
    pub held: Vec<String>,
    /// Whether that source is in the mixer now.
    pub present: bool,
    /// The source that talks: `guest-talkback` (the operator's browser
    /// microphone, published to `/guest/talkback/whip`) unless another input
    /// was chosen. It is kept muted on the programme.
    pub source: String,
}

/// `event/tally`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    /// Source id to "program", "preview" or "off".
    pub sources: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskRequest {
    /// The id a long running method answered with. Spelled `id` on the REST
    /// route, where it is in the path, and `task_id` everywhere else, which
    /// is what 03 section 6 calls it.
    pub task_id: String,
}

pub type TaskState = String;
/// The values api_level 1 knows for [`TaskState`].
pub const TASK_STATE_VALUES: &[&str] = &["running", "completed", "failed", "cancelled"];

/// What `task.get` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskView {
    /// Seconds since the task was started.
    pub age_secs: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The method that started it, so a client reading a list knows what it is
    /// looking at.
    pub kind: String,
    /// How long to wait before asking again, while it is still running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll_interval_ms: Option<u64>,
    /// 0 to 1 where the work can say, absent where it cannot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
    /// The body the method would have answered with, once it is done.
    pub result: Value,
    /// What it is doing now, one word, where the work says: `downloading`,
    /// `installing` and `starting` for `plugin.add`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    pub state: TaskState,
    pub task_id: String,
}

/// `ext.telemetry`. Accepts `false` to mean off, `true` for the default rate,
/// or an object naming it.
pub type TelemetryExt = Value;

/// `template.check`: read a template the way `template.save` and
/// `source.add` would, without writing anything, and say what to fix.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateCheckRequest {
    /// An HTML template's whole document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Or a template by name, as `template.list` gives it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// An SVG template's whole document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg: Option<String>,
}

/// The answer to `template.check`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateChecked {
    /// True when nothing at level `error` was found.
    pub ok: bool,
    pub problems: Vec<TemplateProblem>,
    /// The template as it reads, when it reads at all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<TemplateInfo>,
}

/// A template and its SVG.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateDoc {
    /// What sort of graphic it is, for a picker: lower-third, ticker, bug,
    /// score, title, background, foreground, countdown, slate. HTML only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub description: String,
    pub fields: Vec<TemplateField>,
    /// `svg` (absent) or `html`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<TemplateFormat>,
    pub height: u32,
    /// The HTML as written, for an HTML template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The name `template:<name>` adds it by: a pack name such as
    /// `news-lower-third`, or a library file name such as `my-bar.svg`.
    pub name: String,
    /// True for a design that covers the whole picture on purpose: a
    /// background, a title card, a slate. HTML only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opaque: Option<bool>,
    pub origin: TemplateOrigin,
    /// How long its own way out takes, in milliseconds. Give the scene item
    /// `"exit": {"type": "hold", "duration_ms": <this>}` so it stays drawn
    /// while it plays. HTML only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_ms: Option<u32>,
    /// The SVG as written, with its `{{field}}` markers in place. Empty for
    /// an HTML template.
    pub svg: String,
    pub title: String,
    /// The address to give `source.add`.
    pub uri: String,
    /// The size the SVG declares, which is the canvas it was designed on.
    pub width: u32,
}

/// One named field of a template.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateField {
    /// What it shows when the source's params do not say. For `accent`,
    /// `text` and `panel` the station's brand colours come before this.
    pub default: String,
    /// The width, in the template's own units, a text holding this field is
    /// shrunk to fit inside. Absent for a field that is never shrunk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<f64>,
    /// What a form calls it.
    pub label: String,
    /// The name in `{{name}}` and in `params.fields`: lower case letters,
    /// digits and underscores.
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: FieldType,
}

/// The answer to `template.fields`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateFields {
    pub fields: Vec<FieldValue>,
    pub id: String,
    /// Where a client sets a field with `source.set`: `params.fields.<name>`.
    pub path: String,
    /// The template's name.
    pub template: String,
}

/// `template.fields`: the fields of a running graphic.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateFieldsRequest {
    /// The source id of a `template/source`.
    pub id: String,
}

/// What a template is written in.
pub type TemplateFormat = String;
/// The values api_level 1 knows for [`TemplateFormat`].
pub const TEMPLATE_FORMAT_VALUES: &[&str] = &["svg", "html"];

/// `template.get`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateGetRequest {
    /// A pack name or a library file name, as `template.list` gives it.
    pub name: String,
}

/// One template, as `template.list` and `template.get` describe it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateInfo {
    /// What sort of graphic it is, for a picker: lower-third, ticker, bug,
    /// score, title, background, foreground, countdown, slate. HTML only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub description: String,
    pub fields: Vec<TemplateField>,
    /// `svg` (absent) or `html`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<TemplateFormat>,
    pub height: u32,
    /// The name `template:<name>` adds it by: a pack name such as
    /// `news-lower-third`, or a library file name such as `my-bar.svg`.
    pub name: String,
    /// True for a design that covers the whole picture on purpose: a
    /// background, a title card, a slate. HTML only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opaque: Option<bool>,
    pub origin: TemplateOrigin,
    /// How long its own way out takes, in milliseconds. Give the scene item
    /// `"exit": {"type": "hold", "duration_ms": <this>}` so it stays drawn
    /// while it plays. HTML only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_ms: Option<u32>,
    pub title: String,
    /// The address to give `source.add`.
    pub uri: String,
    /// The size the SVG declares, which is the canvas it was designed on.
    pub width: u32,
}

/// The answer to `template.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateList {
    /// Library files that look like templates and would not read, and why.
    pub errors: Vec<String>,
    pub templates: Vec<TemplateInfo>,
}

/// Where a template comes from.
pub type TemplateOrigin = String;
/// The values api_level 1 knows for [`TemplateOrigin`].
pub const TEMPLATE_ORIGIN_VALUES: &[&str] = &["pack", "library"];

/// One thing wrong with a template, and what to do about it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateProblem {
    /// What to change, in words a model can act on.
    pub fix: String,
    /// `error` stops it being saved or drawn; `warning` is drawn as it is.
    pub level: String,
    /// What is wrong, quoting the part of the file it is in.
    pub problem: String,
}

/// `template.save`: check an SVG template and write it into the media
/// library.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateSaveRequest {
    /// The whole HTML document of an HTML template, saved as `<name>.html`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The file name, ending `.svg` or not (it is added). One segment, no
    /// slashes.
    pub name: String,
    /// Write over a library file of the same name. Every source drawing it
    /// is drawn again with the new SVG, on air, with no rebuild.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
    /// The whole SVG document. Leave it empty and give `html` to save an
    /// HTML template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg: Option<String>,
}

/// The answer to `template.save`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateSaved {
    /// Where it was written on the mixer.
    pub path: String,
    /// The sources drawing this template that were drawn again with it.
    pub redrawn: Vec<String>,
    pub template: TemplateInfo,
}

/// `program.thumbnail`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThumbnailRequest {
    /// Pixels across, 16 to 320, made even. 320 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `core.info.tls`: what the control port answers HTTPS with.
///
/// Enough for a page to say "open this address, accept the certificate
/// warning once, and check the fingerprint is this one".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TlsInfo {
    /// SHA-256 of the machine's local certificate authority, which signed a
    /// certificate this mixer made and is what a phone is told to trust. Its
    /// certificate is served at `/ca.crt`. Absent for an operator's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authority: Option<String>,
    /// SHA-256 of the certificate, upper case hex in colon separated pairs,
    /// the way a browser's certificate viewer shows it.
    pub fingerprint: String,
    /// The host names and addresses a self signed certificate was made for.
    /// Empty for an operator's own certificate.
    pub names: Vec<String>,
    /// Where the certificate came from: `self_signed` (made by this mixer) or
    /// `files` (the operator's own, from `[control.tls] cert` and `key`).
    pub source: String,
    /// `https://` addresses this mixer can be opened at, the LAN one first.
    pub urls: Vec<String>,
}

/// `token.create`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenCreateRequest {
    /// A slug to use as the id. Made from the label when absent, with `-2`,
    /// `-3` on the end when that one is taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// What a person calls the device: "Sam's phone". Defaults to "Phone".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `read`, `operate` (the default) or `admin`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
}

/// What `token.create` answers with. The only time the secret is shown.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenCreated {
    /// When it was made, RFC 3339 in UTC.
    pub created: String,
    /// Recorded against every take in `program.history`, like any token id.
    pub id: String,
    pub label: String,
    pub scope: Scope,
    /// The secret. Send it as `Authorization: Bearer <token>`, or open the
    /// page at `https://<host>:<port>/#token=<token>`. It cannot be read back.
    pub token: String,
}

/// What the calling token is allowed to do, echoed back so a surface can grey
/// out what it cannot reach instead of discovering it at the first refusal.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenInfo {
    /// "none" or "required": whether destructive calls need a confirm token.
    pub confirm: String,
    pub id: String,
    /// MCP tool profile this token is meant for: "standard", "minimal" or "headend".
    pub profile: String,
    pub rehearsal: bool,
    pub scopes: Vec<String>,
}

/// `token.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenList {
    pub tokens: Vec<DeviceToken>,
}

/// `token.revoke`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenRevokeRequest {
    /// The device token's id, from `token.list`.
    pub id: String,
}

/// What `token.revoke` answers with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenRevoked {
    pub revoked: DeviceToken,
}

/// A token's own safety numbers, `[[tokens]] safety = { .. }`.
///
/// The core's `[safety]` table is the default. A human token may move any of
/// these in either direction; a token marked `agent` may only make them
/// harder, which is enforced in `godwinmix_core::safety`. Held here rather
/// than in the engine because the dispatcher has the token and not the config.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenSafety {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash_guard: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_takes_per_minute: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_hold_ms: Option<u64>,
}

/// `tool.call`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolCallRequest {
    /// The tool's own arguments, as its input schema describes them.
    pub arguments: Value,
    /// `<plugin>/<tool>`, or the bare tool name when only one plugin has it.
    pub name: String,
    /// A source id, for a tool of a source plugin. A source plugin runs one
    /// process per source, and this says which one answers: `skip` on the
    /// playlist called `lobby`, not on every playlist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Which sound tracks a rendition converts.
pub type Tracks = String;
/// The values api_level 1 knows for [`Tracks`].
pub const TRACKS_VALUES: &[&str] = &["first", "all"];

/// One conversion. `video` and `audio` are a rendition's wants: left out,
/// that half is passed through as it comes, so a profile with neither is a
/// pass through.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TranscodeProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioWant>,
    /// True for a built in profile, which cannot be changed or removed. Set
    /// by the station; ignored when sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin: Option<bool>,
    /// A slug. The built in ones are listed by `headend.channel.list`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Further pictures of the same programme for the HLS output, each a
    /// variant of its own in the master playlist beside `video`, so a
    /// player on a weak connection can step down: 720p under a 1080p
    /// `video`, say. Every one shares the sound. A field left out of one is
    /// taken from `video`, so a rung can be just a size and a bitrate. The
    /// channel's other outputs carry `video` alone. Needs `video`.
    pub ladder: Vec<VideoWant>,
    /// What the screen calls it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoWant>,
}

/// Where an item sits and how it is sized.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transform {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    /// Normalised 0 to 1 within the item's own box: (0,0) top left, (0.5,0.5)
    /// centre, (1,1) bottom right.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Vec2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit2>,
    /// The rectangle the content is fitted into, in canvas pixels. Absent
    /// means the content's own size, scaled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
    /// Canvas pixels, of the item's anchor point.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Vec2>,
    /// Degrees, clockwise, about the anchor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vec2>,
}

/// A name, or an object.
pub type Transition = Value;

/// A named transition between two scenes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transition2 {
    pub duration_ms: u32,
    pub id: Id,
    pub name: String,
    pub params: Value,
    #[serde(rename = "type")]
    pub r#type: String,
}

/// `program.transitions`: every transition a take may name on this core.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransitionCatalogue {
    /// What a name on its own runs for, in milliseconds.
    pub default_duration_ms: u64,
    /// The directions `wipe`, `slide` and `push` take.
    pub directions: Vec<String>,
    /// The four easings every transition takes as `params.easing`.
    pub easings: Vec<String>,
    /// The edges an item transition takes.
    pub edges: Vec<String>,
    /// What an item's `enter` and `exit` may be.
    pub item_transitions: Vec<String>,
    /// The longest a transition may run, in milliseconds.
    pub max_duration_ms: u64,
    pub transitions: Vec<TransitionEntry>,
}

/// One name a take accepts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransitionEntry {
    /// The duration a collection stores with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    pub name: String,
    /// `built-in`, `collection` (a named transition the scene collection
    /// stores) or `plugin`.
    pub origin: String,
    /// The params it reads, for a built in one.
    pub params: Vec<String>,
    /// The type underneath a collection's name, which is the name itself for
    /// the other two.
    #[serde(rename = "type")]
    pub r#type: String,
}

/// How a take gets there. See docs/reference/transitions.md.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransitionRequest {
    /// How long it takes. 0 is a cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// direction, easing, colour, clip... See list_transitions.
    pub params: BTreeMap<String, Value>,
    /// fade, wipe, slide, push, zoom, dip... See list_transitions.
    #[serde(rename = "type")]
    pub r#type: String,
}

/// What a surface starts with: the layout, the theme and the gallery mode.
///
/// Chosen by a preset (`preset.apply`), carried in `core.info` and pushed as
/// `event/ui.changed`. None of it changes what the core does. It exists so the
/// first page a volunteer sees is the one their preset chose rather than the
/// one the last person to use this browser chose. 05 section 3b is where the
/// four gallery modes are defined.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiDefaults {
    /// `live`, `snapshot`, `icon` or `label`. Absent means the surface asks
    /// the machine, which is what `gmx doctor` proposes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gallery: Option<String>,
    /// Slot to panels, top to bottom. Empty means the surface's own default.
    pub layout: BTreeMap<String, Value>,
    /// The preset that set these, so a surface knows one has been applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    /// A theme id the surface resolves, for example `dark` or `calm`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
}

/// What `ui.style.get` and `ui.style.set` answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiStyle {
    pub bytes: i64,
    /// The stylesheet as kept, empty when there is none.
    pub css: String,
    /// Where the page loads it from.
    pub href: String,
    pub max_bytes: i64,
    /// Changes each time it is set, so a page can ask for the new one past
    /// its cache: `/custom.css?v=<version>`.
    pub version: u64,
}

/// `ui.style.set`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiStyleSetRequest {
    /// The whole stylesheet. An empty one puts the theme back as it was.
    pub css: String,
}

/// One record as it was and as it is.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Update {
    pub after: Record,
    pub before: Record,
}

/// `plugin.update`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePluginRequest {
    pub id: String,
    /// Where the new build comes from. Defaults to wherever this plugin was
    /// installed from last time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// `user.add`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserAddRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<ConfirmPolicy>,
    /// Lower case letters, digits, `.`, `-` and `_`, up to 32 characters.
    pub name: String,
    /// At least 8 characters.
    pub password: String,
    /// `view`, `operate` (the default) or `admin`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
}

/// What `user.add`, `user.update`, `user.reset_password` and `user.remove`
/// answer with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserChanged {
    /// How many sessions the change ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sessions_ended: Option<i64>,
    pub user: UserInfo,
}

/// One account, without its password.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserInfo {
    /// `required` asks for a confirmation before a destructive call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<ConfirmPolicy>,
    /// When it was made, RFC 3339 in UTC.
    pub created: String,
    /// A disabled account cannot sign in, and its sessions are ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// The username. Also the id every take is recorded against in
    /// `program.history`.
    pub name: String,
    pub role: Role,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety: Option<TokenSafety>,
    /// How many sessions are signed in now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sessions: Option<i64>,
}

/// `user.list`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserList {
    pub users: Vec<UserInfo>,
}

/// `user.remove` and `user.sessions`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserNameRequest {
    pub name: String,
}

/// `user.reset_password`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPasswordRequest {
    pub name: String,
    /// The new password, at least 8 characters.
    pub password: String,
}

/// `user.sessions` with no name lists everybody's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSessionsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// `user.sign_out`: one session by its id, or every session of one user.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSignOutRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

/// `user.update`: whatever is given changes, the rest stays.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserUpdateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm: Option<ConfirmPolicy>,
    /// True ends every session of the account at once and refuses its sign in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ValidateRequest {
    /// Leave it out to check the whole collection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

/// `scene.validate`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Validation {
    pub findings: Vec<Finding>,
    /// True when there is nothing to fix.
    pub ok: bool,
}

/// A point or a pair of factors.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vec2 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

pub type VideoCodec = String;
/// The values api_level 1 knows for [`VideoCodec`].
pub const VIDEO_CODEC_VALUES: &[&str] = &["other", "h264", "h265", "av1", "vp8", "vp9", "mpeg2", "prores"];

/// A picture as it is: codec, size, rate, bitrate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoShape {
    /// Measured or configured. 0 when unknown (a raw source).
    pub bitrate_kbps: u32,
    pub codec: VideoCodec,
    pub fps: Fps,
    pub height: u32,
    /// 0 when unknown.
    pub keyframe_ms: u32,
    pub width: u32,
}

/// The video an output wants. Every field left out is taken from the source.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoWant {
    /// The shape the source's picture is shown at, which `pad` and `crop`
    /// fit by. Left out (`auto`), the shape the stream says: a 704x480
    /// picture flagged 16:9 fills a 16:9 frame. `16:9` or `4:3` overrides
    /// it for a broadcaster that flags its picture wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect: Option<SourceAspect>,
    /// B frames between references. The catalogue's (none, for live) when
    /// left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bframes: Option<u8>,
    /// Target bitrate. A copy is kept when the source is within
    /// `bitrate_tolerance` of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<u32>,
    /// Fraction either way a source's bitrate may differ and still be copied.
    /// 0.25 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate_tolerance: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<VideoCodec>,
    /// Off when left out: an interlaced picture is scaled as it comes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deinterlace: Option<Deinterlace>,
    /// How a deinterlace makes the missing lines. `yadif` when left out.
    /// It runs on the CPU whatever the method: GStreamer has no GPU
    /// deinterlace, so on an NVIDIA card the picture goes down for it and
    /// back up, and the scale and the encode stay on the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deinterlace_method: Option<DeinterlaceMethod>,
    /// Only a GPU encoder, or only one on the CPU. Left out, the planner
    /// takes a GPU encoder first and the CPU when the GPU is full or has
    /// none of this codec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoder: Option<EncoderPick>,
    /// How a picture of another shape goes into the size asked for. Pad when
    /// left out, in black, which is what scaling has always done.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<Fps>,
    /// Which NVIDIA GPU the decode, the scale and the encode run on. Left
    /// out, the station's `[hardware] gpus` decides: the first card, or
    /// spread over every card as `auto` is. A channel placed by `auto` stays
    /// on its card while it runs; `gpu.rebalance` places it again. A card
    /// this machine does not have is taken as `auto`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<GpuPick>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Keyframe interval in frames of the source's own rate, as Flussonic's
    /// `gop` is written. Taken over `keyframe_ms` when both are set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyframe_frames: Option<u32>,
    /// Keyframe interval. Renditions in one ladder share it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyframe_ms: Option<u32>,
    /// Convert a larger source at its own size: a source taller than
    /// `height` comes out at its own height, up to `max_height`, with the
    /// frame's shape kept, and a smaller one at `width` x `height`. So one
    /// profile at 1280x720 with `max_height` 1080 makes 1080p of an HD
    /// source and 720p of the rest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_source: Option<MatchSource>,
    /// The colour of the bars a pad fit adds, `#rrggbb`. Black when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pad_color: Option<String>,
    /// The encoder's speed and quality preset in its own words (`p4` on
    /// NVENC, `veryfast` on x264). The catalogue's when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

/// `[vitals]`, and what `vitals.set` changes: the thresholds, and whether
/// to keep a mosaic up for the picture alarms while nobody is looking.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VitalsConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarms: Option<bool>,
    /// An 8 bit luma at or under which a pixel counts as black. 38 is ten
    /// percent of the way from video black (16) to white (235), the figure
    /// ffmpeg's blackdetect uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_luma: Option<u8>,
    /// The share of pixels that must be black for the picture to be.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_ratio: Option<f64>,
    /// Seconds a picture must stay black before `black` is raised. 0: off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub black_secs: Option<f64>,
    /// Continuity errors within `window_secs` that raise `cc-errors`. 0: off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc_errors: Option<u64>,
    /// The mean luma difference between two samples, 0 to 1, under which the
    /// picture counts as unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeze_diff: Option<f64>,
    /// Seconds a picture must stay unchanged before `freeze` is raised. 0: off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeze_secs: Option<f64>,
    /// Packets lost within `window_secs` that raise `loss`. 0: off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loss: Option<u64>,
    /// The peak level in dBFS under which the sound counts as quiet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence_db: Option<f64>,
    /// Seconds the sound must stay quiet before `silence` is raised. 0: off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence_secs: Option<f64>,
    /// Seconds without a single packet of input before `stall` is raised.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stall_secs: Option<f64>,
    /// The window the two counters are judged over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_secs: Option<f64>,
}

/// The ways a watch link offers, read off its address.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatchWays {
    /// The length of an LL-HLS part, 0 for none.
    pub part_ms: u32,
    /// The length segments are cut to.
    pub segment_ms: u32,
    /// `fast`, `webrtc`, `llhls` and `hls`, fastest first, as the address
    /// names them. `hls` is always there. A build without WebRTC elements
    /// leaves `fast` and `webrtc` off the watch page even when named here;
    /// `core.info` lists the `whep` feature where they work.
    pub ways: Vec<String>,
}

/// Where an item sits on the canvas when it is placed.
pub type Zone = String;
/// The values api_level 1 knows for [`Zone`].
pub const ZONE_VALUES: &[&str] = &["full", "lower-third", "bug", "top", "bottom", "center", "overlay"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgramTookEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_running_time_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_id: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScenePatchEvent {
    pub added: Vec<BTreeMap<String, Value>>,
    /// The client's own sequence number, from the `seq` on the command, so a drag discards echoes of moves it has already drawn past.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_seq: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub removed: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<i64>,
    /// Who asked for the change, so a client suppresses the echo of its own edits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_client: Option<String>,
    pub updated: Vec<Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewChangedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceStateEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<SourceState>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceEndedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_end: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceBackupOnEvent {
    /// The source drawn in its place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    /// How long it had been without a picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lost_ms: Option<i64>,
    /// The source that went down.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourceBackupOffEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourcePositionEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputStateEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reconnects: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<OutputState>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdbreakChangedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ad: Option<AdStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiChangedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<UiDefaults>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HookBlockedEvent {
    /// The hook name, for example take.before.
    pub hook: String,
    /// The plugin that owns it, or the URL or command when it came from [[hooks]] in the config.
    pub plugin: String,
    /// What went wrong and what to do about it.
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaChangedEvent {
    pub conversion: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelChangedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelRemovedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChannelRefusedEvent {
    /// The publisher's address.
    pub from: String,
    /// The channel, or the application name asked for when no channel has it.
    pub id: String,
    /// The stream name asked for. Empty when the name was the key.
    pub stream: String,
    pub why: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ErrorAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<Severity2>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TelemetryEvent {
    /// fraction of the picture at or below black, 0 to 1
    pub black: f64,
    pub freeze: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lufs_i: Option<f64>,
    /// short term loudness over three seconds, approximated from the programme meter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lufs_s: Option<f64>,
    /// how much the picture changed since the last frame, 0 to 1
    pub shot: f64,
    pub silence: bool,
    /// source id to 1 when it is live and 0 otherwise
    pub sources: BTreeMap<String, Value>,
    /// milliseconds since the Unix epoch
    pub ts: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupChangedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup: Option<SetupStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedFailedEvent {
    /// The binding, when it was a write that failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<String>,
    /// What went wrong and what to do about it. Never carries a header value.
    pub error: String,
    pub failures: i64,
    /// The feed.
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedRecoveredEvent {
    /// The binding, when it was a write that failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<String>,
    pub failures: i64,
    /// The feed.
    pub id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FxAssignedEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned: Option<FxAssignments>,
}

/// What a method is, for a surface that builds its own menu or its own REST call.
#[derive(Debug, Clone, Copy)]
pub struct MethodInfo {
    pub name: &'static str,
    pub summary: &'static str,
    pub scope: &'static str,
    pub mutating: bool,
    pub destructive: bool,
    pub rest: Option<(&'static str, &'static str)>,
}

pub const METHODS: [MethodInfo; 316] = [
    MethodInfo { name: "account.change_password", summary: "Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/account/change_password")) },
    MethodInfo { name: "account.get", summary: "Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/account")) },
    MethodInfo { name: "adbreak.end", summary: "Cut a running ad short, or disarm one that is scheduled.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/adbreak/end")) },
    MethodInfo { name: "adbreak.start", summary: "Interrupt the programme with a clip, then rejoin live when it ends.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/adbreak/start")) },
    MethodInfo { name: "agent.setup", summary: "Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/agent/setup")) },
    MethodInfo { name: "agent.state", summary: "The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/agent/state")) },
    MethodInfo { name: "agent.tools", summary: "The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder.", scope: "admin", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/agent/tools")) },
    MethodInfo { name: "audio.bus.add", summary: "Add a bus beside the programme mix, live. Nothing is built for buses until the first one.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/audio/bus/add")) },
    MethodInfo { name: "audio.bus.list", summary: "The programme master, every bus with its sends, and the sources marked cue.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/audio/bus/list")) },
    MethodInfo { name: "audio.bus.remove", summary: "Take a bus out, live. Refused while an output takes its sound from it.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/audio/bus/remove")) },
    MethodInfo { name: "audio.bus.set", summary: "Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/audio/bus/set")) },
    MethodInfo { name: "audio.cue.set", summary: "Mark or clear a source for the cue bus. `solo` clears every other mark first.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/audio/cue/set")) },
    MethodInfo { name: "audio.device.list", summary: "The sound outputs on the mixer's machine that a bus can play on.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/audio/device/list")) },
    MethodInfo { name: "audio.master.set", summary: "Move the programme's master fader or mute. Only what is named moves.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/audio/master/set")) },
    MethodInfo { name: "audio.send.set", summary: "Set how much of one source goes to one bus. 0 takes it off the bus.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/audio/send/set")) },
    MethodInfo { name: "channel.add", summary: "Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {\"kind\": \"programme\"} for this mixer's programme, {\"kind\": \"pull\", \"url\": ...} for a stream it pulls, or an encoder publishing to it when left out.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels")) },
    MethodInfo { name: "channel.certificate.generate", summary: "Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/certificate/generate")) },
    MethodInfo { name: "channel.certificate.set", summary: "Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/certificate/set")) },
    MethodInfo { name: "channel.destination.add", summary: "Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/destination/add")) },
    MethodInfo { name: "channel.destination.remove", summary: "Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/channels/{id}/destination/remove")) },
    MethodInfo { name: "channel.destination.set", summary: "Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/destination")) },
    MethodInfo { name: "channel.destination.to_output", summary: "Send the programme where one of a channel's destinations points, with its key and format, as a new output. The key is read inside the core and never sent back. `remove` (on unless false) takes the destination off the channel.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/destination/to_output")) },
    MethodInfo { name: "channel.get", summary: "One channel.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/channels/{id}")) },
    MethodInfo { name: "channel.key.add", summary: "Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/key/add")) },
    MethodInfo { name: "channel.key.remove", summary: "Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/channels/{id}/key/remove")) },
    MethodInfo { name: "channel.key.reveal", summary: "Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key.", scope: "admin", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/key/reveal")) },
    MethodInfo { name: "channel.link.add", summary: "Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/link/add")) },
    MethodInfo { name: "channel.link.list", summary: "A channel's viewer links, shown or hidden, in the order a viewer sees them.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/link/list")) },
    MethodInfo { name: "channel.link.remove", summary: "Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/channels/{id}/link/remove")) },
    MethodInfo { name: "channel.link.set", summary: "Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/link")) },
    MethodInfo { name: "channel.list", summary: "Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/channels")) },
    MethodInfo { name: "channel.remove", summary: "Remove a channel and forget its keys. Sources it made that no scene holds go with it.", scope: "admin", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/channels/{id}")) },
    MethodInfo { name: "channel.set", summary: "Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/set")) },
    MethodInfo { name: "channel.thumbnail", summary: "A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/channels/{id}/thumbnail")) },
    MethodInfo { name: "codec.list", summary: "Every codec and element in the catalogue, which of them this machine actually has, and what it would pick.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/codecs")) },
    MethodInfo { name: "config.get", summary: "The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set.", scope: "admin", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/config")) },
    MethodInfo { name: "config.reset", summary: "Put settings back to their defaults by taking them out of the config file. Answers like config.set.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/config/reset")) },
    MethodInfo { name: "config.schema", summary: "Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart).", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/config/schema")) },
    MethodInfo { name: "config.set", summary: "Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/config/set")) },
    MethodInfo { name: "core.api", summary: "Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/core/api")) },
    MethodInfo { name: "core.doctor", summary: "The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/core/doctor")) },
    MethodInfo { name: "core.info", summary: "What this core is, what it can do, and where its edges are.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/core/info")) },
    MethodInfo { name: "core.restart", summary: "Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/core/restart")) },
    MethodInfo { name: "core.session_log", summary: "The append only record of everything that happened, back as far as you ask.", scope: "admin", mutating: true, destructive: false, rest: Some(("GET", "/api/v1/core/session_log")) },
    MethodInfo { name: "core.shutdown", summary: "Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/core/shutdown")) },
    MethodInfo { name: "core.startup_report", summary: "How long each stage of the start took, and what was over the 250 ms mark.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/core/startup_report")) },
    MethodInfo { name: "core.status", summary: "The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/core/status")) },
    MethodInfo { name: "core.subscribe", summary: "Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush.", scope: "read", mutating: false, destructive: false, rest: None },
    MethodInfo { name: "device.discover", summary: "Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/device/discover")) },
    MethodInfo { name: "feed.add", summary: "Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/add")) },
    MethodInfo { name: "feed.binding.add", summary: "Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/binding/add")) },
    MethodInfo { name: "feed.binding.pause", summary: "Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/binding/pause")) },
    MethodInfo { name: "feed.binding.remove", summary: "Forget a binding. What it wrote stays on air.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/binding/remove")) },
    MethodInfo { name: "feed.binding.set", summary: "Change a binding's selection or target. Only what is named changes, and the value is written again at once.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/binding/set")) },
    MethodInfo { name: "feed.list", summary: "Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/feed/list")) },
    MethodInfo { name: "feed.pause", summary: "Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/pause")) },
    MethodInfo { name: "feed.refresh", summary: "Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/refresh")) },
    MethodInfo { name: "feed.remove", summary: "Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/remove")) },
    MethodInfo { name: "feed.set", summary: "Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of \"__secret__\" keeps the stored one.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/feed/set")) },
    MethodInfo { name: "feed.test", summary: "Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written.", scope: "operate", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/feed/test")) },
    MethodInfo { name: "filter.add", summary: "Hang a filter on one source or on the programme, live.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/filters")) },
    MethodInfo { name: "filter.cutout", summary: "Whether the cutouts are ready: how many are still opening their model, and so draw nothing of the camera, and how many cut the person out.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/filters/{id}/cutout")) },
    MethodInfo { name: "filter.list", summary: "Every filter in place, with what it is and where it sits.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/filters")) },
    MethodInfo { name: "filter.remove", summary: "Take a filter out of the pipeline.", scope: "operate", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/filters/{id}")) },
    MethodInfo { name: "filter.set", summary: "Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/filters/{id}/set")) },
    MethodInfo { name: "fx.assign", summary: "Choose the transition a take uses when it names none, for one scene or for every take.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/fx/assign")) },
    MethodInfo { name: "fx.fire", summary: "Play an effect over the programme once: drawn on top of whatever is on air until its clip ends.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/fx/fire")) },
    MethodInfo { name: "fx.import", summary: "Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/fx/import")) },
    MethodInfo { name: "fx.list", summary: "The imported transitions and effects, with what each is and whether it runs on the GPU here.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/fx/list")) },
    MethodInfo { name: "fx.preview", summary: "A moving preview of an item: twelve frames side by side in one JPEG, made once and kept.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/fx/preview")) },
    MethodInfo { name: "fx.remove", summary: "Delete an imported item from the library. The starter set cannot be deleted.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/fx/remove")) },
    MethodInfo { name: "fx.set", summary: "Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/fx/set")) },
    MethodInfo { name: "gallery.duplicate", summary: "Copy an item, shipped ones included, under a new name.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/duplicate")) },
    MethodInfo { name: "gallery.edit", summary: "Change an item's name, tags, description, zone or the values it fills its fields with.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/edit")) },
    MethodInfo { name: "gallery.export", summary: "Write gallery items to one zip on the mixer, to carry a look to another mixer.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/export")) },
    MethodInfo { name: "gallery.import", summary: "Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/import")) },
    MethodInfo { name: "gallery.list", summary: "The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/gallery/list")) },
    MethodInfo { name: "gallery.place", summary: "Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/place")) },
    MethodInfo { name: "gallery.preview", summary: "A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/gallery/preview")) },
    MethodInfo { name: "gallery.remove", summary: "Delete a saved item and its files. Refused while a source shows it.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/gallery/remove")) },
    MethodInfo { name: "gallery.save", summary: "Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/save")) },
    MethodInfo { name: "gallery.show", summary: "Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gallery/show")) },
    MethodInfo { name: "governor.calibrate", summary: "Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/governor/calibrate")) },
    MethodInfo { name: "governor.status", summary: "The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/governor/status")) },
    MethodInfo { name: "gpu.rebalance", summary: "Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/gpu/rebalance")) },
    MethodInfo { name: "gpu.status", summary: "Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/gpu/status")) },
    MethodInfo { name: "guest.invite.create", summary: "Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/guest/invite/create")) },
    MethodInfo { name: "guest.invite.link", summary: "An invite's link and QR code again, to copy or show.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/guest/invite/link")) },
    MethodInfo { name: "guest.invite.list", summary: "Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/guest/invite/list")) },
    MethodInfo { name: "guest.invite.revoke", summary: "Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/guest/invite/revoke")) },
    MethodInfo { name: "guest.talkback.set", summary: "Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/guest/talkback/set")) },
    MethodInfo { name: "headend.channel.add", summary: "Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/headend/channel/add")) },
    MethodInfo { name: "headend.channel.bulk", summary: "The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/headend/channel/bulk")) },
    MethodInfo { name: "headend.channel.follow", summary: "Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/headend/channel/follow")) },
    MethodInfo { name: "headend.channel.list", summary: "Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/headend/channel/list")) },
    MethodInfo { name: "headend.channel.remove", summary: "Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/headend/channel/remove")) },
    MethodInfo { name: "headend.channel.update", summary: "Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/headend/channel/update")) },
    MethodInfo { name: "headend.export", summary: "The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/headend/export")) },
    MethodInfo { name: "headend.import", summary: "Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/headend/import")) },
    MethodInfo { name: "headend.profile.remove", summary: "Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/headend/profile/remove")) },
    MethodInfo { name: "headend.profile.save", summary: "Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/headend/profile/save")) },
    MethodInfo { name: "headend.scan", summary: "Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add.", scope: "admin", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/headend/scan")) },
    MethodInfo { name: "headend.status", summary: "Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/headend/status")) },
    MethodInfo { name: "hls.sign", summary: "A viewer link to one HLS output that stops working after a time, and can be held to one address.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/hls/sign")) },
    MethodInfo { name: "log.gst", summary: "Raise GStreamer's own debug categories for a while, then let them fall back on their own.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/log/gst")) },
    MethodInfo { name: "log.levels", summary: "Every log level override in force, and the GStreamer categories still raised.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/log/levels")) },
    MethodInfo { name: "log.set", summary: "Change one instance's or one module's log level while the mixer runs.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/log/set")) },
    MethodInfo { name: "lut.import", summary: "Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/lut/import")) },
    MethodInfo { name: "lut.list", summary: "Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/lut/list")) },
    MethodInfo { name: "lut.preset.remove", summary: "Delete a saved preset.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/lut/preset/remove")) },
    MethodInfo { name: "lut.preset.save", summary: "Save a look under a name: a LUT, how much of it, and a colour correction before it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/lut/preset/save")) },
    MethodInfo { name: "lut.preview", summary: "Small JPEG pictures of looks on a source, or on a test card, for a picker.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/lut/preview")) },
    MethodInfo { name: "lut.remove", summary: "Delete an imported LUT. The built in ones cannot be deleted.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/lut/remove")) },
    MethodInfo { name: "machine.status", summary: "The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/machine/status")) },
    MethodInfo { name: "media.convert", summary: "Transcode a library file to a web safe copy, in the background.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/{id}/convert")) },
    MethodInfo { name: "media.folder.add", summary: "Make a folder in the media library, inside another when the name has a / in it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/folder/add")) },
    MethodInfo { name: "media.folder.list", summary: "Every folder in the media library with how many files are in it, and every tag in use.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/media/folder/list")) },
    MethodInfo { name: "media.folder.move", summary: "Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/folder/move")) },
    MethodInfo { name: "media.folder.remove", summary: "Remove a media folder, moving what is in it up a level or to the top first. No file is deleted.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/folder/remove")) },
    MethodInfo { name: "media.list", summary: "The clips in the library, with durations, whether each has audio, its folder and its tags. Narrow it by folder, tag or words.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/media")) },
    MethodInfo { name: "media.move", summary: "Move library files into another folder, or rename one, on disk. Sources using them follow.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/{id}/move")) },
    MethodInfo { name: "media.remove", summary: "Delete a library file and its converted copy. Refused while it is a live source.", scope: "operate", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/media/{id}")) },
    MethodInfo { name: "media.tag", summary: "Change the tags of one library file or several: replace them, add some, or take some off.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/{id}/tag")) },
    MethodInfo { name: "media.upload", summary: "Stream a file into the library. HTTP only: the body is the file.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/media/upload")) },
    MethodInfo { name: "network.share", summary: "Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/network/share")) },
    MethodInfo { name: "node.discover", summary: "Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/nodes/{id}/discover")) },
    MethodInfo { name: "node.enrol", summary: "Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/nodes/{id}/enrol")) },
    MethodInfo { name: "node.get", summary: "One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/nodes/{id}")) },
    MethodInfo { name: "node.list", summary: "Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/nodes")) },
    MethodInfo { name: "node.remove", summary: "Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again.", scope: "admin", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/nodes/{id}")) },
    MethodInfo { name: "output.add", summary: "Send the programme to another destination. The encoder is shared, so adding one costs nothing on air.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/outputs")) },
    MethodInfo { name: "output.get", summary: "One destination.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/outputs/{id}")) },
    MethodInfo { name: "output.list", summary: "Every destination, with its state, reconnect count and how much is buffered.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/outputs")) },
    MethodInfo { name: "output.reconnect", summary: "Drop and re-establish one destination's connection now, without waiting for its reconnect policy.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/outputs/{id}/reconnect")) },
    MethodInfo { name: "output.remove", summary: "Stop sending to a destination and forget it. Other outputs are unaffected.", scope: "operate", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/outputs/{id}")) },
    MethodInfo { name: "output.set", summary: "Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/outputs/{id}/set")) },
    MethodInfo { name: "output.start", summary: "Send to a stopped destination again, with the address and key it kept.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/outputs/{id}/start")) },
    MethodInfo { name: "output.stop", summary: "Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/outputs/{id}/stop")) },
    MethodInfo { name: "path.create", summary: "Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/path/create")) },
    MethodInfo { name: "path.list", summary: "The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown.", scope: "operate", mutating: true, destructive: false, rest: Some(("GET", "/api/v1/path/list")) },
    MethodInfo { name: "pipeline.clock", summary: "The clock every pipeline is running against, and how far each one has got.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/pipeline/clock")) },
    MethodInfo { name: "pipeline.dot", summary: "One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/pipeline/dot")) },
    MethodInfo { name: "pipeline.latency", summary: "How much delay one pipeline is carrying, and which stage put it there.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/pipeline/latency")) },
    MethodInfo { name: "pipeline.list", summary: "Every pipeline running right now, by the name the other pipeline methods accept.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/pipeline/list")) },
    MethodInfo { name: "pipeline.queues", summary: "Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/pipeline/queues")) },
    MethodInfo { name: "plugin.add", summary: "Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/plugins")) },
    MethodInfo { name: "plugin.describe", summary: "One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/plugins/{id}/describe")) },
    MethodInfo { name: "plugin.disable", summary: "Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/plugins/{id}/disable")) },
    MethodInfo { name: "plugin.enable", summary: "Turn a plugin back on. It registers what it declares and its instances start.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/plugins/{id}/enable")) },
    MethodInfo { name: "plugin.gallery", summary: "Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/plugins/gallery")) },
    MethodInfo { name: "plugin.list", summary: "Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/plugins")) },
    MethodInfo { name: "plugin.reload", summary: "Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/plugins/{id}/reload")) },
    MethodInfo { name: "plugin.remove", summary: "Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers.", scope: "admin", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/plugins/{id}")) },
    MethodInfo { name: "plugin.search", summary: "Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/plugins/search")) },
    MethodInfo { name: "plugin.settings.get", summary: "A plugin's settings as they stand, with its schema beside them.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/plugins/{id}/settings")) },
    MethodInfo { name: "plugin.settings.set", summary: "Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/plugins/{id}/settings")) },
    MethodInfo { name: "plugin.stats", summary: "Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/plugins/{id}/stats")) },
    MethodInfo { name: "plugin.update", summary: "Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/plugins/{id}/update")) },
    MethodInfo { name: "presence.list", summary: "Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/presence/list")) },
    MethodInfo { name: "presence.set", summary: "Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/presence/set")) },
    MethodInfo { name: "preset.apply", summary: "Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/preset/apply")) },
    MethodInfo { name: "preset.list", summary: "Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/preset/list")) },
    MethodInfo { name: "preset.save", summary: "Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/preset/save")) },
    MethodInfo { name: "preview.close", summary: "Give up a raw frame socket. The socket goes when the last holder closes it.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/preview/close")) },
    MethodInfo { name: "preview.open", summary: "Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/preview/open")) },
    MethodInfo { name: "program.get", summary: "What is on air, the programme running time, and what revert would go back to.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/program")) },
    MethodInfo { name: "program.golive", summary: "One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/program/golive")) },
    MethodInfo { name: "program.history", summary: "The last hundred takes, newest first, with the token that asked for each.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/program/history")) },
    MethodInfo { name: "program.key.list", summary: "The downstream keys on air, bottom first.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/program/key/list")) },
    MethodInfo { name: "program.key.set", summary: "Put a scene on air as a downstream key, above whatever is taken, or take it off.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/program/key/set")) },
    MethodInfo { name: "program.revert", summary: "Take back to the shot before this one.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/program/revert")) },
    MethodInfo { name: "program.take", summary: "Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/program/take")) },
    MethodInfo { name: "program.thumbnail", summary: "What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/program/thumbnail")) },
    MethodInfo { name: "program.transitions", summary: "Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/program/transitions")) },
    MethodInfo { name: "project.export", summary: "This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets.", scope: "admin", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/project/export")) },
    MethodInfo { name: "project.import", summary: "Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/project/import")) },
    MethodInfo { name: "prompter.get", summary: "The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/prompter")) },
    MethodInfo { name: "prompter.load", summary: "Put a script on the prompter, at the top and paused unless play is true.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/load")) },
    MethodInfo { name: "prompter.pause", summary: "Stop the prompter where it is.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/pause")) },
    MethodInfo { name: "prompter.play", summary: "Start the prompter scrolling, at speed when given. From the end it starts again at the top.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/play")) },
    MethodInfo { name: "prompter.rows", summary: "The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/prompter/rows")) },
    MethodInfo { name: "prompter.script.get", summary: "One prompter script with its text.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/prompter/script/get")) },
    MethodInfo { name: "prompter.script.list", summary: "Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/prompter/script/list")) },
    MethodInfo { name: "prompter.script.remove", summary: "Forget a prompter script. When it is on the prompter the screens go empty.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/script/remove")) },
    MethodInfo { name: "prompter.script.save", summary: "Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/script/save")) },
    MethodInfo { name: "prompter.seek", summary: "Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by).", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/seek")) },
    MethodInfo { name: "prompter.set", summary: "Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/set")) },
    MethodInfo { name: "prompter.speed", summary: "Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/prompter/speed")) },
    MethodInfo { name: "rendition.plan", summary: "What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/rendition/plan")) },
    MethodInfo { name: "rendition.presets", summary: "Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/rendition/presets")) },
    MethodInfo { name: "replay.event.delete", summary: "Forget a replay event. The recording it pointed at is not touched.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/event/delete")) },
    MethodInfo { name: "replay.event.list", summary: "Every replay event, oldest first.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/replay/event/list")) },
    MethodInfo { name: "replay.event.rename", summary: "Give a replay event a name.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/event/rename")) },
    MethodInfo { name: "replay.get", summary: "Whether replay is on, each angle's buffer depth and size, and every event.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/replay")) },
    MethodInfo { name: "replay.mark", summary: "Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/mark")) },
    MethodInfo { name: "replay.play", summary: "Play an event, or the last seconds of an angle, on a replay source, added if it is not there.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/play")) },
    MethodInfo { name: "replay.save", summary: "Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/save")) },
    MethodInfo { name: "replay.set", summary: "Change a playing replay's angle or speed, from the frame it is on.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/set")) },
    MethodInfo { name: "replay.start", summary: "Record these angles, each the last `seconds`. Called again, it changes them in place.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/replay/start")) },
    MethodInfo { name: "replay.stop", summary: "Stop recording, free every buffer and forget every event.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/replay/stop")) },
    MethodInfo { name: "scene.add", summary: "Make an empty scene, or one built from a set of sources.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes")) },
    MethodInfo { name: "scene.apply_graphic", summary: "Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/apply_graphic")) },
    MethodInfo { name: "scene.apply_layout", summary: "Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/apply_layout")) },
    MethodInfo { name: "scene.create_from", summary: "A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/create_from")) },
    MethodInfo { name: "scene.duplicate", summary: "A copy of a scene with new ids throughout, so editing the copy cannot touch the original.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/{id}/duplicate")) },
    MethodInfo { name: "scene.edit.apply", summary: "Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/edit/apply")) },
    MethodInfo { name: "scene.edit.begin", summary: "Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/edit/begin")) },
    MethodInfo { name: "scene.edit.discard", summary: "Throw a draft away. The live document is untouched.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/edit/discard")) },
    MethodInfo { name: "scene.export", summary: "The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/export")) },
    MethodInfo { name: "scene.get", summary: "One scene: its records and where every item actually lands on the canvas.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/{id}")) },
    MethodInfo { name: "scene.graphic.list", summary: "Every graphic template this core can place, with what each one takes.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/graphic/list")) },
    MethodInfo { name: "scene.history.mark", summary: "Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/history/mark")) },
    MethodInfo { name: "scene.import", summary: "Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/import")) },
    MethodInfo { name: "scene.import.obs", summary: "Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/import/obs")) },
    MethodInfo { name: "scene.item.add", summary: "Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/add")) },
    MethodInfo { name: "scene.item.align", summary: "Line items up on an edge: left, right, top, bottom, center-x or center-y.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/align")) },
    MethodInfo { name: "scene.item.arrange_grid", summary: "Lay items out in a grid of `cols` columns.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/arrange_grid")) },
    MethodInfo { name: "scene.item.bind", summary: "Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/bind")) },
    MethodInfo { name: "scene.item.copy", summary: "Copy an item into another scene. The copy keeps the transform and the filters and gets a new id.", scope: "operate", mutating: true, destructive: false, rest: Some(("GET", "/api/v1/scenes/item/copy")) },
    MethodInfo { name: "scene.item.cover_canvas", summary: "Put items over the whole canvas, filling it and letting the overflow go.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/cover_canvas")) },
    MethodInfo { name: "scene.item.distribute", summary: "Space items evenly between the two on the ends, horizontally or vertically.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/distribute")) },
    MethodInfo { name: "scene.item.filter.add", summary: "Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/filter/add")) },
    MethodInfo { name: "scene.item.filter.remove", summary: "Take a filter off an item.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/scenes/item/filter/remove")) },
    MethodInfo { name: "scene.item.filter.set", summary: "Change one of an item's filters, or turn it off without taking it out.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/filter/set")) },
    MethodInfo { name: "scene.item.fit_to_canvas", summary: "Put items over the whole canvas, keeping their aspect ratio inside it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/fit_to_canvas")) },
    MethodInfo { name: "scene.item.group", summary: "Put items into a group. The picture does not change.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/group")) },
    MethodInfo { name: "scene.item.match_size", summary: "Make items the same size as another one.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/match_size")) },
    MethodInfo { name: "scene.item.move", summary: "Move an item to another scene, keeping its transform and filters.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/move")) },
    MethodInfo { name: "scene.item.remove", summary: "Take an item off a scene.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/scenes/item/remove")) },
    MethodInfo { name: "scene.item.reorder", summary: "Move an item up or down the stack, between two named neighbours.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/reorder")) },
    MethodInfo { name: "scene.item.schema", summary: "What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/item/schema")) },
    MethodInfo { name: "scene.item.set", summary: "Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/set")) },
    MethodInfo { name: "scene.item.ungroup", summary: "Take a group apart, leaving every child exactly where it looked.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/item/ungroup")) },
    MethodInfo { name: "scene.layout.copy", summary: "Read one scene's geometry, to paste onto another.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/layout/copy")) },
    MethodInfo { name: "scene.layout.list", summary: "The layouts that ship with the core, with the parameters each one takes.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/layout/list")) },
    MethodInfo { name: "scene.layout.paste", summary: "Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/layout/paste")) },
    MethodInfo { name: "scene.list", summary: "Every scene in the collection, with how many items it has, the sources it draws and whether it is armed.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes")) },
    MethodInfo { name: "scene.params.get", summary: "The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/params/get")) },
    MethodInfo { name: "scene.params.set", summary: "Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/params/set")) },
    MethodInfo { name: "scene.preview.frame", summary: "A still of the armed scene as base64 JPEG, the floor every client has.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/preview/frame")) },
    MethodInfo { name: "scene.preview.set", summary: "Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/preview/set")) },
    MethodInfo { name: "scene.redo", summary: "Put back what your undo took away.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/redo")) },
    MethodInfo { name: "scene.remove", summary: "Delete a scene. What is on air is not touched.", scope: "operate", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/scenes/{id}")) },
    MethodInfo { name: "scene.rename", summary: "Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/{id}/rename")) },
    MethodInfo { name: "scene.transaction.abort", summary: "Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/transaction/abort")) },
    MethodInfo { name: "scene.transaction.begin", summary: "Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/transaction/begin")) },
    MethodInfo { name: "scene.transaction.commit", summary: "Apply the batch.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/transaction/commit")) },
    MethodInfo { name: "scene.undo", summary: "Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/scenes/undo")) },
    MethodInfo { name: "scene.validate", summary: "Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/scenes/validate")) },
    MethodInfo { name: "setup.get", summary: "Where one piece stands, without starting anything.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/setup")) },
    MethodInfo { name: "setup.list", summary: "Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/setup/list")) },
    MethodInfo { name: "setup.start", summary: "Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/setup/start")) },
    MethodInfo { name: "sfx.import", summary: "Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sfx/import")) },
    MethodInfo { name: "sfx.list", summary: "Every sound pad, with its label, gain, bus and key, and the plays sounding now.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/sfx/list")) },
    MethodInfo { name: "sfx.play", summary: "Fire a pad once into the programme mix, or its bus. Several can sound at once.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sfx/play")) },
    MethodInfo { name: "sfx.remove", summary: "Delete a pad and its file, stopping any play of it first.", scope: "operate", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/sfx/remove")) },
    MethodInfo { name: "sfx.set", summary: "Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sfx/set")) },
    MethodInfo { name: "sfx.stop", summary: "Stop one play by id, every play of a pad by name, or with neither every pad sounding.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sfx/stop")) },
    MethodInfo { name: "show.add", summary: "Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows")) },
    MethodInfo { name: "show.add_many", summary: "Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/add_many")) },
    MethodInfo { name: "show.close", summary: "Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/close")) },
    MethodInfo { name: "show.list", summary: "Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/shows")) },
    MethodInfo { name: "show.open", summary: "Put a closed show back in the tab row. One that closing stopped starts again.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/open")) },
    MethodInfo { name: "show.output.add", summary: "Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/output/add")) },
    MethodInfo { name: "show.output.remove", summary: "Stop one output of a show without compositing and forget it, key and all.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/shows/{id}/output/remove")) },
    MethodInfo { name: "show.output.set", summary: "Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/output")) },
    MethodInfo { name: "show.remove", summary: "Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with.", scope: "admin", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/shows/{id}")) },
    MethodInfo { name: "show.remove_many", summary: "Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/shows/remove_many")) },
    MethodInfo { name: "show.rename", summary: "Give a show another name. Its id stays.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/rename")) },
    MethodInfo { name: "show.set", summary: "Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/set")) },
    MethodInfo { name: "show.start", summary: "Start a stopped or failed show.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/start")) },
    MethodInfo { name: "show.stats", summary: "Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/shows/stats")) },
    MethodInfo { name: "show.stop", summary: "Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/shows/{id}/stop")) },
    MethodInfo { name: "snapshot.get", summary: "One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/snapshot/{id}")) },
    MethodInfo { name: "source.add", summary: "Add a source while the mixer runs. Answers with the id it got and the whole source record.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources")) },
    MethodInfo { name: "source.audio.set", summary: "Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/audio")) },
    MethodInfo { name: "source.backup.return", summary: "Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/backup/return")) },
    MethodInfo { name: "source.backup.stay", summary: "Keep the backup on even once the source is back, until source.backup.return.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/backup/stay")) },
    MethodInfo { name: "source.duplicate", summary: "Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/duplicate")) },
    MethodInfo { name: "source.get", summary: "One source. Refused with the ids that exist when there is no such source.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/sources/{id}")) },
    MethodInfo { name: "source.group", summary: "Put sources in a tray folder. A tag for finding things, not a group on the canvas.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/group")) },
    MethodInfo { name: "source.key_color", summary: "The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/key_color")) },
    MethodInfo { name: "source.list", summary: "Every source, with its state, whether it has video and audio, and its fader.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/sources")) },
    MethodInfo { name: "source.missing", summary: "Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/missing")) },
    MethodInfo { name: "source.on_loss.clear", summary: "Take a source's backup away. If the backup is on now, the source is drawn as itself again at once.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/on_loss/clear")) },
    MethodInfo { name: "source.on_loss.set", summary: "Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/on_loss")) },
    MethodInfo { name: "source.page.input", summary: "Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/page/input")) },
    MethodInfo { name: "source.page.navigate", summary: "Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/page/navigate")) },
    MethodInfo { name: "source.remove", summary: "Remove a source. If it is on programme the mixer cuts to the slate first.", scope: "operate", mutating: true, destructive: true, rest: Some(("DELETE", "/api/v1/sources/{id}")) },
    MethodInfo { name: "source.restart", summary: "Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/restart")) },
    MethodInfo { name: "source.restore", summary: "Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/restore")) },
    MethodInfo { name: "source.seek", summary: "Move a seekable source to a position. Answers with where it actually landed.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/seek")) },
    MethodInfo { name: "source.set", summary: "Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/sources/{id}/set")) },
    MethodInfo { name: "task.cancel", summary: "Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/tasks/{id}/cancel")) },
    MethodInfo { name: "task.get", summary: "How a piece of long running work is getting on, and its answer once it has one.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/tasks/{id}")) },
    MethodInfo { name: "task.list", summary: "Every background job this core knows about, newest first.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/tasks")) },
    MethodInfo { name: "template.check", summary: "Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/template/check")) },
    MethodInfo { name: "template.fields", summary: "A running graphic's fields: each one's label, type, default and what it shows now.", scope: "read", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/template/fields")) },
    MethodInfo { name: "template.get", summary: "One template, with its SVG or HTML as written.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/template")) },
    MethodInfo { name: "template.list", summary: "The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/template/list")) },
    MethodInfo { name: "template.save", summary: "Check an SVG or HTML template and write it into the media library.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/template/save")) },
    MethodInfo { name: "token.create", summary: "Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/token/create")) },
    MethodInfo { name: "token.list", summary: "Every device token: its id, label, scope and when it was made. Never a secret.", scope: "admin", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/token/list")) },
    MethodInfo { name: "token.revoke", summary: "Take a device token back. The device's next call is refused, including on a connection it already has open.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/token/revoke")) },
    MethodInfo { name: "tool.call", summary: "Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/tool/call")) },
    MethodInfo { name: "ui.style.get", summary: "The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/ui/style/get")) },
    MethodInfo { name: "ui.style.set", summary: "Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/ui/style/set")) },
    MethodInfo { name: "user.add", summary: "Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/user/add")) },
    MethodInfo { name: "user.list", summary: "Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password.", scope: "admin", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/user/list")) },
    MethodInfo { name: "user.remove", summary: "Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain.", scope: "admin", mutating: true, destructive: true, rest: Some(("POST", "/api/v1/user/remove")) },
    MethodInfo { name: "user.reset_password", summary: "Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/user/reset_password")) },
    MethodInfo { name: "user.sessions", summary: "The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen.", scope: "admin", mutating: false, destructive: false, rest: Some(("POST", "/api/v1/user/sessions")) },
    MethodInfo { name: "user.sign_out", summary: "End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/user/sign_out")) },
    MethodInfo { name: "user.update", summary: "Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role.", scope: "admin", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/user/update")) },
    MethodInfo { name: "vitals.get", summary: "This show's health (its state and alarms, null in the first second) and the thresholds they are judged by.", scope: "read", mutating: false, destructive: false, rest: Some(("GET", "/api/v1/vitals")) },
    MethodInfo { name: "vitals.set", summary: "Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second.", scope: "operate", mutating: true, destructive: false, rest: Some(("POST", "/api/v1/vitals/set")) },
];

pub const EVENT_NAMES: [&str; 42] = [
    "snapshot",
    "program.took",
    "scene.patch",
    "preview.changed",
    "source.state",
    "source.ended",
    "source.backup.on",
    "source.backup.off",
    "source.position",
    "output.state",
    "adbreak.changed",
    "ui.changed",
    "hook.blocked",
    "media.changed",
    "channel.changed",
    "channel.removed",
    "channel.refused",
    "meters",
    "tally",
    "alert",
    "telemetry",
    "agent.state",
    "multiview.layout",
    "multiview.frame",
    "preview.frame",
    "programme.frame",
    "setup.changed",
    "resync",
    "flush",
    "rendition.plan",
    "governor.shed",
    "show.changed",
    "show.removed",
    "show.health",
    "feed.failed",
    "feed.recovered",
    "presence.changed",
    "prompter.changed",
    "prompter.script.changed",
    "guest.changed",
    "fx.assigned",
    "health",
];

pub const EXT_KEYS: [&str; 9] = [
    "multiview",
    "meters",
    "tally",
    "positions",
    "thumb",
    "preview",
    "programme",
    "telemetry",
    "agent",
];

/// One event off the wire, already parsed into its payload.
///
/// `Other` is not a failure: a core a level ahead sends events this build has
/// never heard of, and a client that panicked on one would be useless.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The full state, and the sequence number it is current as of. Sent on subscribe and after any change the deltas cannot describe.
    Snapshot(Snapshot),
    /// The programme changed. Carries the running time the cut landed on, so a client can see how close a scheduled take was to its mark.
    ProgramTook(ProgramTookEvent),
    /// One change to the scene document, as records rather than a snapshot: what was added, what changed with its before and after, and what was removed. One per transaction, batched and ended by event/flush.
    ScenePatch(ScenePatchEvent),
    /// A scene was armed, or the arming was cleared. The armed scene is the preview, and program.take with no argument takes it.
    PreviewChanged(PreviewChangedEvent),
    /// A source moved between connecting, live, stalled and failed.
    SourceState(SourceStateEvent),
    /// A clip's last frame has gone out to the programme. at_end says what it does now: repeat plays it again from the start, hold keeps the last frame up, and leave holds it while the programme moves to the armed scene or the one on air before the clip.
    SourceEnded(SourceEndedEvent),
    /// A source with on_loss went down for its after_secs and its backup is now                       drawn in its place, everywhere it appears. Sent again with the next                       backup when the first is down too and the chain moves on.
    SourceBackupOn(SourceBackupOnEvent),
    /// The backup is no longer drawn in the source's place. reason is returned                       (the source came back and stayed steady), operator (source.backup.return),                       cleared (the rule was taken off) or backup_down (the backup went down too                       and nothing else could stand in).
    SourceBackupOff(SourceBackupOffEvent),
    /// How far through a seekable source has got, a few times a second. Never sent for a camera, which has no position to report.
    SourcePosition(SourcePositionEvent),
    /// A destination connected, dropped or is retrying.
    OutputState(OutputStateEvent),
    /// An ad break was armed, went on air, or ended.
    AdbreakChanged(AdbreakChangedEvent),
    /// The surface defaults changed: a preset was applied, or an operator set the layout, theme or gallery mode by hand. Nothing on air moves.
    UiChanged(UiChangedEvent),
    /// A hook did not get its say: it did not answer inside its timeout, or the thing behind it could not be reached. Whatever the hook was attached to went ahead anyway, which is the rule that keeps a slow hook off the frame path. See 03 section 8.
    HookBlocked(HookBlockedEvent),
    /// A file in the library was uploaded, deleted, moved, renamed or tagged, or its conversion moved on. `name` is its path in the library, and empty when a folder was made, moved or removed.
    MediaChanged(MediaChangedEvent),
    /// A channel changed: made, renamed, switched on or off, a key made or taken back, a stream went live, learned its codecs or left. Carries the whole channel, keys as hints only.
    ChannelChanged(ChannelChangedEvent),
    /// A channel was removed. Its publishers were turned away and its keys forgotten.
    ChannelRemoved(ChannelRemovedEvent),
    /// A publisher was turned away: no key, a wrong key, a channel switched off, or a name somebody else is already publishing. why is the sentence the encoder was sent. A key is never in it.
    ChannelRefused(ChannelRefusedEvent),
    /// Peak dBFS for the programme bus, every source and every audio bus, in one message at 10 per second. Replaces the separate meter events on /ws.
    Meters(Meters),
    /// Which sources are on programme, on preview, or off. Derived by the core so a Stream Deck does not have to.
    Tally(Tally),
    /// Something an operator should see. Also written to the log and to the alert webhook.
    Alert(AlertEvent),
    /// Numbers instead of a picture, up to ten times a second and under 200 bytes: the shot change score, the black ratio, a freeze flag, short term and integrated loudness, a silence flag and which sources are live. From cheap probes on the raw programme frames, which run only while a client is subscribed.
    Telemetry(TelemetryEvent),
    /// The agent.state document, pushed when a telemetry threshold crosses or a take lands, with `why` naming which and a snapshot URL beside it. Edge triggered and at most one a second, so a picture that stays black is one message rather than one a tick.
    AgentState(BTreeMap<String, Value>),
    /// How to read the binary frames that follow: the cells, and the layout id carried in every frame header.
    MultiviewLayout(MultiviewLayout),
    /// 16 byte header then JPEG, decoded by [`crate::frames::parse_frame`].
    MultiviewFrame(crate::frames::Frame),
    /// 16 byte header then JPEG, decoded by [`crate::frames::parse_frame`].
    PreviewFrame(crate::frames::Frame),
    /// 16 byte header then JPEG, decoded by [`crate::frames::parse_frame`].
    ProgrammeFrame(crate::frames::Frame),
    /// A piece the mixer sets up on first use moved on: the browser renderer or a first party plugin started setting up, got further through its download, became ready or stopped. `message` is for a person; `detail` names paths and commands for a developer.
    SetupChanged(SetupChangedEvent),
    /// This client fell behind and events were dropped. Re-subscribe for a fresh snapshot; nothing between from_seq and the new snapshot arrives.
    Resync(Resync),
    /// The end of a batch. Render here and not before, so a client never paints half an update.
    Flush(Flush),
    /// The programme's rendition plan changed: an output that asks for a rendition was added, changed or removed, or the governor stopped or brought back an encoder. plan is what rendition.plan answers.
    RenditionPlan(RenditionPlanEvent),
    /// The machine ran short while on air and the governor stopped something to keep what is on air whole: what it was and why. It is brought back by itself when there is room again.
    GovernorShed(ShedNote),
    /// A show was added, renamed, started, stopped, died or came back. Sent by the station to every client, whichever show it is looking at.
    ShowChanged(ShowChanged),
    /// A show was removed. Its process was stopped first.
    ShowRemoved(ShowRemovedEvent),
    /// A show's health changed state, or an alarm began or ended. Never sent for a number alone: read those with show.stats.
    ShowHealth(ShowHealthEvent),
    /// A feed could not be read (a refused connection, a timeout, a body that would not parse, a response over 4 MB), or one of its bindings could not write what it read. `binding` names the binding when it was the write. Sent on the first failure in a row, not on every retry; what was last written stays on air.
    FeedFailed(FeedFailedEvent),
    /// A feed or a binding that was failing works again. `failures` is how many attempts in a row failed before this one.
    FeedRecovered(FeedRecoveredEvent),
    /// Somebody connected to /rpc, left, or said which scene they are editing. Carries the whole list, as presence.list answers it. Sent only to a client that subscribed to it, and nothing is worked out while nobody has.
    PresenceChanged(PresenceList),
    /// The prompter moved: a script was loaded, it was played, paused, sped up, sent to a marker, or its look changed. Carries the whole state. Nothing is sent while it scrolls; a screen works out where it is from position, at_ms and speed.
    PrompterChanged(PrompterState),
    /// A script was saved or removed. The text is not carried: ask prompter.script.get, or prompter.rows for the one on the prompter.
    PrompterScriptChanged(ScriptChanged),
    /// An invite was made, revoked or ran out, a guest joined, went live or left, or talkback was held or let go. Carries the whole list, as guest.invite.list answers it, without any key.
    GuestChanged(GuestList),
    /// fx.assign changed the transition a take uses when it names none, for one scene or for every take. Carries every assignment, as fx.list answers them in assigned, so an open page follows a choice made on another.
    FxAssigned(FxAssignedEvent),
    /// This show's health changed: its state (ok, warning, alarm, off) or the kinds of its alarms, never a number alone. From a show that composites; the station sends it on to every client as show.health with the show's id. docs/reference/show-health.md says what each alarm watches.
    Health(HealthEvent),
    /// An event name this api_level does not know, with its params as they came.
    Other { name: String, params: Value },
}

impl Event {
    /// Parse one `event/...` notification. Unknown names and payloads that do
    /// not fit become [`Event::Other`] rather than an error.
    pub fn parse(name: &str, params: Value) -> Event {
        let pattern = name.strip_prefix("event/").unwrap_or(name);
        match pattern {
            "snapshot" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Snapshot(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "program.took" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ProgramTook(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "scene.patch" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ScenePatch(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "preview.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::PreviewChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "source.state" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::SourceState(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "source.ended" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::SourceEnded(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "source.backup.on" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::SourceBackupOn(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "source.backup.off" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::SourceBackupOff(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "source.position" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::SourcePosition(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "output.state" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::OutputState(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "adbreak.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::AdbreakChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "ui.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::UiChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "hook.blocked" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::HookBlocked(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "media.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::MediaChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "channel.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ChannelChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "channel.removed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ChannelRemoved(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "channel.refused" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ChannelRefused(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "meters" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Meters(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "tally" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Tally(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "alert" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Alert(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "telemetry" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Telemetry(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "agent.state" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::AgentState(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "multiview.layout" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::MultiviewLayout(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "setup.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::SetupChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "resync" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Resync(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "flush" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Flush(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "rendition.plan" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::RenditionPlan(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "governor.shed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::GovernorShed(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "show.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ShowChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "show.removed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ShowRemoved(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "show.health" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::ShowHealth(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "feed.failed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::FeedFailed(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "feed.recovered" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::FeedRecovered(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "presence.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::PresenceChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "prompter.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::PrompterChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "prompter.script.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::PrompterScriptChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "guest.changed" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::GuestChanged(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "fx.assigned" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::FxAssigned(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            "health" => match serde_json::from_value(params.clone()) {
                Ok(payload) => Event::Health(payload),
                Err(_) => Event::Other { name: pattern.to_string(), params },
            },
            _ => Event::Other { name: pattern.to_string(), params },
        }
    }

    /// The name after `event/`, whatever the variant.
    pub fn name(&self) -> &str {
        match self {
            Event::Snapshot(_) => "snapshot",
            Event::ProgramTook(_) => "program.took",
            Event::ScenePatch(_) => "scene.patch",
            Event::PreviewChanged(_) => "preview.changed",
            Event::SourceState(_) => "source.state",
            Event::SourceEnded(_) => "source.ended",
            Event::SourceBackupOn(_) => "source.backup.on",
            Event::SourceBackupOff(_) => "source.backup.off",
            Event::SourcePosition(_) => "source.position",
            Event::OutputState(_) => "output.state",
            Event::AdbreakChanged(_) => "adbreak.changed",
            Event::UiChanged(_) => "ui.changed",
            Event::HookBlocked(_) => "hook.blocked",
            Event::MediaChanged(_) => "media.changed",
            Event::ChannelChanged(_) => "channel.changed",
            Event::ChannelRemoved(_) => "channel.removed",
            Event::ChannelRefused(_) => "channel.refused",
            Event::Meters(_) => "meters",
            Event::Tally(_) => "tally",
            Event::Alert(_) => "alert",
            Event::Telemetry(_) => "telemetry",
            Event::AgentState(_) => "agent.state",
            Event::MultiviewLayout(_) => "multiview.layout",
            Event::MultiviewFrame(_) => "multiview.frame",
            Event::PreviewFrame(_) => "preview.frame",
            Event::ProgrammeFrame(_) => "programme.frame",
            Event::SetupChanged(_) => "setup.changed",
            Event::Resync(_) => "resync",
            Event::Flush(_) => "flush",
            Event::RenditionPlan(_) => "rendition.plan",
            Event::GovernorShed(_) => "governor.shed",
            Event::ShowChanged(_) => "show.changed",
            Event::ShowRemoved(_) => "show.removed",
            Event::ShowHealth(_) => "show.health",
            Event::FeedFailed(_) => "feed.failed",
            Event::FeedRecovered(_) => "feed.recovered",
            Event::PresenceChanged(_) => "presence.changed",
            Event::PrompterChanged(_) => "prompter.changed",
            Event::PrompterScriptChanged(_) => "prompter.script.changed",
            Event::GuestChanged(_) => "guest.changed",
            Event::FxAssigned(_) => "fx.assigned",
            Event::Health(_) => "health",
            Event::Other { name, .. } => name,
        }
    }
}

/// One method per protocol method. Thin wrappers over [`Client::call`], so a
/// method the core gains is one regenerated line here.
impl Client {
    /// Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused.
    pub async fn account_change_password(&self, params: &AccountPasswordRequest) -> Result<SignedOut> {
        self.call("account.change_password", params).await
    }

    /// Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all.
    pub async fn account_get(&self) -> Result<AccountInfo> {
        self.call("account.get", &serde_json::json!({})).await
    }

    /// Cut a running ad short, or disarm one that is scheduled.
    pub async fn adbreak_end(&self) -> Result<BTreeMap<String, Value>> {
        self.call("adbreak.end", &serde_json::json!({})).await
    }

    /// Interrupt the programme with a clip, then rejoin live when it ends.
    pub async fn adbreak_start(&self, params: &AdBreakRequest) -> Result<BTreeMap<String, Value>> {
        self.call("adbreak.start", params).await
    }

    /// Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it.
    pub async fn agent_setup(&self, params: &SetupRequest) -> Result<Setup> {
        self.call("agent.setup", params).await
    }

    /// The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing.
    pub async fn agent_state(&self, params: &AgentStateRequest) -> Result<BTreeMap<String, Value>> {
        self.call("agent.state", params).await
    }

    /// The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder.
    pub async fn agent_tools(&self) -> Result<Vec<Detected>> {
        self.call("agent.tools", &serde_json::json!({})).await
    }

    /// Add a bus beside the programme mix, live. Nothing is built for buses until the first one.
    pub async fn audio_bus_add(&self, params: &BusConfig) -> Result<BusStatus> {
        self.call("audio.bus.add", params).await
    }

    /// The programme master, every bus with its sends, and the sources marked cue.
    pub async fn audio_bus_list(&self) -> Result<AudioStatus> {
        self.call("audio.bus.list", &serde_json::json!({})).await
    }

    /// Take a bus out, live. Refused while an output takes its sound from it.
    pub async fn audio_bus_remove(&self, params: &BusIdRequest) -> Result<BusIdRequest> {
        self.call("audio.bus.remove", params).await
    }

    /// Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card.
    pub async fn audio_bus_set(&self, params: &BusSetRequest) -> Result<BusStatus> {
        self.call("audio.bus.set", params).await
    }

    /// Mark or clear a source for the cue bus. `solo` clears every other mark first.
    pub async fn audio_cue_set(&self, params: &CueSetRequest) -> Result<AudioStatus> {
        self.call("audio.cue.set", params).await
    }

    /// The sound outputs on the mixer's machine that a bus can play on.
    pub async fn audio_device_list(&self) -> Result<AudioDeviceList> {
        self.call("audio.device.list", &serde_json::json!({})).await
    }

    /// Move the programme's master fader or mute. Only what is named moves.
    pub async fn audio_master_set(&self, params: &MasterSetRequest) -> Result<MasterConfig> {
        self.call("audio.master.set", params).await
    }

    /// Set how much of one source goes to one bus. 0 takes it off the bus.
    pub async fn audio_send_set(&self, params: &SendSetRequest) -> Result<BusStatus> {
        self.call("audio.send.set", params).await
    }

    /// Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {"kind": "programme"} for this mixer's programme, {"kind": "pull", "url": ...} for a stream it pulls, or an encoder publishing to it when left out.
    pub async fn channel_add(&self, params: &ChannelAddRequest) -> Result<ChannelAdded> {
        self.call("channel.add", params).await
    }

    /// Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step.
    pub async fn channel_certificate_generate(&self, params: &CertificateGenerateRequest) -> Result<CertificateInfo> {
        self.call("channel.certificate.generate", params).await
    }

    /// Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back.
    pub async fn channel_certificate_set(&self, params: &CertificateSetRequest) -> Result<CertificateInfo> {
        self.call("channel.certificate.set", params).await
    }

    /// Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only.
    pub async fn channel_destination_add(&self, params: &AddDestinationRequest) -> Result<BTreeMap<String, Value>> {
        self.call("channel.destination.add", params).await
    }

    /// Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched.
    pub async fn channel_destination_remove(&self, params: &RemoveDestinationRequest) -> Result<BTreeMap<String, Value>> {
        self.call("channel.destination.remove", params).await
    }

    /// Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept.
    pub async fn channel_destination_set(&self, params: &SetDestinationRequest) -> Result<BTreeMap<String, Value>> {
        self.call("channel.destination.set", params).await
    }

    /// Send the programme where one of a channel's destinations points, with its key and format, as a new output. The key is read inside the core and never sent back. `remove` (on unless false) takes the destination off the channel.
    pub async fn channel_destination_to_output(&self, params: &DestinationToOutputRequest) -> Result<BTreeMap<String, Value>> {
        self.call("channel.destination.to_output", params).await
    }

    /// One channel.
    pub async fn channel_get(&self, params: &IdRequest) -> Result<Channel> {
        self.call("channel.get", params).await
    }

    /// Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later.
    pub async fn channel_key_add(&self, params: &ChannelKeyAddRequest) -> Result<KeyAdded> {
        self.call("channel.key.add", params).await
    }

    /// Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched.
    pub async fn channel_key_remove(&self, params: &ChannelKeyRemoveRequest) -> Result<Channel> {
        self.call("channel.key.remove", params).await
    }

    /// Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key.
    pub async fn channel_key_reveal(&self, params: &ChannelKeyRevealRequest) -> Result<KeyRevealed> {
        self.call("channel.key.reveal", params).await
    }

    /// Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel.
    pub async fn channel_link_add(&self, params: &ChannelLinkAddRequest) -> Result<ChannelLinks> {
        self.call("channel.link.add", params).await
    }

    /// A channel's viewer links, shown or hidden, in the order a viewer sees them.
    pub async fn channel_link_list(&self, params: &IdRequest) -> Result<ChannelLinks> {
        self.call("channel.link.list", params).await
    }

    /// Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead.
    pub async fn channel_link_remove(&self, params: &ChannelLinkRemoveRequest) -> Result<ChannelLinks> {
        self.call("channel.link.remove", params).await
    }

    /// Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves.
    pub async fn channel_link_set(&self, params: &ChannelLinkSetRequest) -> Result<ChannelLinks> {
        self.call("channel.link.set", params).await
    }

    /// Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels.
    pub async fn channel_list(&self) -> Result<ChannelList> {
        self.call("channel.list", &serde_json::json!({})).await
    }

    /// Remove a channel and forget its keys. Sources it made that no scene holds go with it.
    pub async fn channel_remove(&self, params: &IdRequest) -> Result<ChannelRemoved> {
        self.call("channel.remove", params).await
    }

    /// Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves.
    pub async fn channel_set(&self, params: &ChannelSetRequest) -> Result<Channel> {
        self.call("channel.set", params).await
    }

    /// A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself.
    pub async fn channel_thumbnail(&self, params: &ChannelThumbnailRequest) -> Result<BTreeMap<String, Value>> {
        self.call("channel.thumbnail", params).await
    }

    /// Every codec and element in the catalogue, which of them this machine actually has, and what it would pick.
    pub async fn codec_list(&self) -> Result<BTreeMap<String, Value>> {
        self.call("codec.list", &serde_json::json!({})).await
    }

    /// The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set.
    pub async fn config_get(&self, params: &ConfigGetRequest) -> Result<ConfigGetResult> {
        self.call("config.get", params).await
    }

    /// Put settings back to their defaults by taking them out of the config file. Answers like config.set.
    pub async fn config_reset(&self, params: &ConfigResetRequest) -> Result<ConfigSetResult> {
        self.call("config.reset", params).await
    }

    /// Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart).
    pub async fn config_schema(&self) -> Result<BTreeMap<String, Value>> {
        self.call("config.schema", &serde_json::json!({})).await
    }

    /// Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart.
    pub async fn config_set(&self, params: &ConfigSetRequest) -> Result<ConfigSetResult> {
        self.call("config.set", params).await
    }

    /// Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`.
    pub async fn core_api(&self) -> Result<BTreeMap<String, Value>> {
        self.call("core.api", &serde_json::json!({})).await
    }

    /// The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints.
    pub async fn core_doctor(&self) -> Result<BTreeMap<String, Value>> {
        self.call("core.doctor", &serde_json::json!({})).await
    }

    /// What this core is, what it can do, and where its edges are.
    pub async fn core_info(&self) -> Result<CoreInfo> {
        self.call("core.info", &serde_json::json!({})).await
    }

    /// Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running.
    pub async fn core_restart(&self) -> Result<RestartAnswer> {
        self.call("core.restart", &serde_json::json!({})).await
    }

    /// The append only record of everything that happened, back as far as you ask.
    pub async fn core_session_log(&self, params: &SessionLogRequest) -> Result<BTreeMap<String, Value>> {
        self.call("core.session_log", params).await
    }

    /// Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call.
    pub async fn core_shutdown(&self) -> Result<BTreeMap<String, Value>> {
        self.call("core.shutdown", &serde_json::json!({})).await
    }

    /// How long each stage of the start took, and what was over the 250 ms mark.
    pub async fn core_startup_report(&self) -> Result<BTreeMap<String, Value>> {
        self.call("core.startup_report", &serde_json::json!({})).await
    }

    /// The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break.
    pub async fn core_status(&self) -> Result<MixerStatus> {
        self.call("core.status", &serde_json::json!({})).await
    }

    /// Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush.
    pub async fn core_subscribe(&self, params: &SubscribeRequest) -> Result<SubscribeResult> {
        self.call("core.subscribe", params).await
    }

    /// Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add.
    pub async fn device_discover(&self, params: &DiscoverRequest) -> Result<BTreeMap<String, Value>> {
        self.call("device.discover", params).await
    }

    /// Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed.
    pub async fn feed_add(&self, params: &FeedAddRequest) -> Result<FeedStatus> {
        self.call("feed.add", params).await
    }

    /// Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes.
    pub async fn feed_binding_add(&self, params: &BindingAddRequest) -> Result<BindingStatus> {
        self.call("feed.binding.add", params).await
    }

    /// Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now.
    pub async fn feed_binding_pause(&self, params: &PauseRequest) -> Result<BindingStatus> {
        self.call("feed.binding.pause", params).await
    }

    /// Forget a binding. What it wrote stays on air.
    pub async fn feed_binding_remove(&self, params: &FeedIdRequest) -> Result<BTreeMap<String, Value>> {
        self.call("feed.binding.remove", params).await
    }

    /// Change a binding's selection or target. Only what is named changes, and the value is written again at once.
    pub async fn feed_binding_set(&self, params: &BindingSetRequest) -> Result<BindingStatus> {
        self.call("feed.binding.set", params).await
    }

    /// Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote.
    pub async fn feed_list(&self) -> Result<FeedList> {
        self.call("feed.list", &serde_json::json!({})).await
    }

    /// Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air.
    pub async fn feed_pause(&self, params: &PauseRequest) -> Result<FeedStatus> {
        self.call("feed.pause", params).await
    }

    /// Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once.
    pub async fn feed_refresh(&self, params: &FeedIdRequest) -> Result<FeedStatus> {
        self.call("feed.refresh", params).await
    }

    /// Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it.
    pub async fn feed_remove(&self, params: &FeedIdRequest) -> Result<BTreeMap<String, Value>> {
        self.call("feed.remove", params).await
    }

    /// Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of "__secret__" keeps the stored one.
    pub async fn feed_set(&self, params: &FeedSetRequest) -> Result<FeedStatus> {
        self.call("feed.set", params).await
    }

    /// Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written.
    pub async fn feed_test(&self, params: &FeedTestRequest) -> Result<FeedTestResult> {
        self.call("feed.test", params).await
    }

    /// Hang a filter on one source or on the programme, live.
    pub async fn filter_add(&self, params: &AddFilterRequest) -> Result<FilterRecord> {
        self.call("filter.add", params).await
    }

    /// Whether the cutouts are ready: how many are still opening their model, and so draw nothing of the camera, and how many cut the person out.
    pub async fn filter_cutout(&self) -> Result<CutoutReadiness> {
        self.call("filter.cutout", &serde_json::json!({})).await
    }

    /// Every filter in place, with what it is and where it sits.
    pub async fn filter_list(&self) -> Result<FilterListing> {
        self.call("filter.list", &serde_json::json!({})).await
    }

    /// Take a filter out of the pipeline.
    pub async fn filter_remove(&self, params: &FilterIdRequest) -> Result<FilterRemoved> {
        self.call("filter.remove", params).await
    }

    /// Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back.
    pub async fn filter_set(&self, params: &SetFilterRequest) -> Result<FilterRecord> {
        self.call("filter.set", params).await
    }

    /// Choose the transition a take uses when it names none, for one scene or for every take.
    pub async fn fx_assign(&self, params: &FxAssignRequest) -> Result<FxAssignments> {
        self.call("fx.assign", params).await
    }

    /// Play an effect over the programme once: drawn on top of whatever is on air until its clip ends.
    pub async fn fx_fire(&self, params: &FxFireRequest) -> Result<FxFired> {
        self.call("fx.fire", params).await
    }

    /// Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture.
    pub async fn fx_import(&self, params: &FxImportRequest) -> Result<FxImported> {
        self.call("fx.import", params).await
    }

    /// The imported transitions and effects, with what each is and whether it runs on the GPU here.
    pub async fn fx_list(&self, params: &FxListRequest) -> Result<FxList> {
        self.call("fx.list", params).await
    }

    /// A moving preview of an item: twelve frames side by side in one JPEG, made once and kept.
    pub async fn fx_preview(&self, params: &FxNameRequest) -> Result<FxPreview> {
        self.call("fx.preview", params).await
    }

    /// Delete an imported item from the library. The starter set cannot be deleted.
    pub async fn fx_remove(&self, params: &FxNameRequest) -> Result<BTreeMap<String, Value>> {
        self.call("fx.remove", params).await
    }

    /// Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect.
    pub async fn fx_set(&self, params: &FxSetRequest) -> Result<FxEntry> {
        self.call("fx.set", params).await
    }

    /// Copy an item, shipped ones included, under a new name.
    pub async fn gallery_duplicate(&self, params: &GalleryDuplicateRequest) -> Result<GallerySaved> {
        self.call("gallery.duplicate", params).await
    }

    /// Change an item's name, tags, description, zone or the values it fills its fields with.
    pub async fn gallery_edit(&self, params: &GalleryEditRequest) -> Result<GallerySaved> {
        self.call("gallery.edit", params).await
    }

    /// Write gallery items to one zip on the mixer, to carry a look to another mixer.
    pub async fn gallery_export(&self, params: &GalleryExportRequest) -> Result<GalleryExported> {
        self.call("gallery.export", params).await
    }

    /// Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them.
    pub async fn gallery_import(&self, params: &GalleryImportRequest) -> Result<GalleryImported> {
        self.call("gallery.import", params).await
    }

    /// The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes.
    pub async fn gallery_list(&self, params: &GalleryListRequest) -> Result<GalleryList> {
        self.call("gallery.list", params).await
    }

    /// Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene.
    pub async fn gallery_place(&self, params: &GalleryPlaceRequest) -> Result<GalleryPlaced> {
        self.call("gallery.place", params).await
    }

    /// A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand.
    pub async fn gallery_preview(&self, params: &GalleryPreviewRequest) -> Result<GalleryPreview> {
        self.call("gallery.preview", params).await
    }

    /// Delete a saved item and its files. Refused while a source shows it.
    pub async fn gallery_remove(&self, params: &GalleryIdRequest) -> Result<BTreeMap<String, Value>> {
        self.call("gallery.remove", params).await
    }

    /// Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set.
    pub async fn gallery_save(&self, params: &GallerySaveRequest) -> Result<GallerySaved> {
        self.call("gallery.save", params).await
    }

    /// Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene.
    pub async fn gallery_show(&self, params: &GalleryShowRequest) -> Result<GalleryShown> {
        self.call("gallery.show", params).await
    }

    /// Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true.
    pub async fn governor_calibrate(&self, params: &CalibrateRequest) -> Result<CalibrateResult> {
        self.call("governor.calibrate", params).await
    }

    /// The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole.
    pub async fn governor_status(&self) -> Result<GovernorStatus> {
        self.call("governor.status", &serde_json::json!({})).await
    }

    /// Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it.
    pub async fn gpu_rebalance(&self, params: &GpuRebalanceRequest) -> Result<GpuRebalance> {
        self.call("gpu.rebalance", params).await
    }

    /// Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one.
    pub async fn gpu_status(&self, params: &GpuStatusRequest) -> Result<GpuStatus> {
        self.call("gpu.status", params).await
    }

    /// Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise.
    pub async fn guest_invite_create(&self, params: &InviteCreateRequest) -> Result<InviteCreated> {
        self.call("guest.invite.create", params).await
    }

    /// An invite's link and QR code again, to copy or show.
    pub async fn guest_invite_link(&self, params: &InviteIdRequest) -> Result<InviteLink> {
        self.call("guest.invite.link", params).await
    }

    /// Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback.
    pub async fn guest_invite_list(&self) -> Result<GuestList> {
        self.call("guest.invite.list", &serde_json::json!({})).await
    }

    /// Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again.
    pub async fn guest_invite_revoke(&self, params: &InviteIdRequest) -> Result<InviteRevoked> {
        self.call("guest.invite.revoke", params).await
    }

    /// Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with.
    pub async fn guest_talkback_set(&self, params: &TalkbackRequest) -> Result<GuestList> {
        self.call("guest.talkback.set", params).await
    }

    /// Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts.
    pub async fn headend_channel_add(&self, params: &ChannelAddRequest2) -> Result<ChannelChange> {
        self.call("headend.channel.add", params).await
    }

    /// The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on.
    pub async fn headend_channel_bulk(&self, params: &ChannelBulkRequest) -> Result<ChannelChange> {
        self.call("headend.channel.bulk", params).await
    }

    /// Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says.
    pub async fn headend_channel_follow(&self, params: &ChannelNames) -> Result<ChannelChange> {
        self.call("headend.channel.follow", params).await
    }

    /// Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has.
    pub async fn headend_channel_list(&self) -> Result<HeadendSetup> {
        self.call("headend.channel.list", &serde_json::json!({})).await
    }

    /// Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back.
    pub async fn headend_channel_remove(&self, params: &ChannelNames) -> Result<ChannelChange> {
        self.call("headend.channel.remove", params).await
    }

    /// Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow.
    pub async fn headend_channel_update(&self, params: &ChannelUpdateRequest) -> Result<ChannelChange> {
        self.call("headend.channel.update", params).await
    }

    /// The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for.
    pub async fn headend_export(&self) -> Result<HeadendExport> {
        self.call("headend.export", &serde_json::json!({})).await
    }

    /// Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing.
    pub async fn headend_import(&self, params: &HeadendImportRequest) -> Result<HeadendImportReport> {
        self.call("headend.import", params).await
    }

    /// Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead.
    pub async fn headend_profile_remove(&self, params: &ProfileRemoveRequest) -> Result<ProfileChange> {
        self.call("headend.profile.remove", params).await
    }

    /// Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change.
    pub async fn headend_profile_save(&self, params: &ProfileSaveRequest) -> Result<ProfileChange> {
        self.call("headend.profile.save", params).await
    }

    /// Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add.
    pub async fn headend_scan(&self, params: &ScanRequest) -> Result<ScanResult> {
        self.call("headend.scan", params).await
    }

    /// Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows.
    pub async fn headend_status(&self) -> Result<HeadendStatus> {
        self.call("headend.status", &serde_json::json!({})).await
    }

    /// A viewer link to one HLS output that stops working after a time, and can be held to one address.
    pub async fn hls_sign(&self, params: &SignRequest) -> Result<SignedLink> {
        self.call("hls.sign", params).await
    }

    /// Raise GStreamer's own debug categories for a while, then let them fall back on their own.
    pub async fn log_gst(&self, params: &LogGstRequest) -> Result<LogGstResult> {
        self.call("log.gst", params).await
    }

    /// Every log level override in force, and the GStreamer categories still raised.
    pub async fn log_levels(&self) -> Result<BTreeMap<String, Value>> {
        self.call("log.levels", &serde_json::json!({})).await
    }

    /// Change one instance's or one module's log level while the mixer runs.
    pub async fn log_set(&self, params: &LogSetRequest) -> Result<BTreeMap<String, Value>> {
        self.call("log.set", params).await
    }

    /// Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library.
    pub async fn lut_import(&self, params: &LutImportRequest) -> Result<LutImported> {
        self.call("lut.import", params).await
    }

    /// Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets.
    pub async fn lut_list(&self, params: &LutListRequest) -> Result<LutList> {
        self.call("lut.list", params).await
    }

    /// Delete a saved preset.
    pub async fn lut_preset_remove(&self, params: &LutNameRequest) -> Result<BTreeMap<String, Value>> {
        self.call("lut.preset.remove", params).await
    }

    /// Save a look under a name: a LUT, how much of it, and a colour correction before it.
    pub async fn lut_preset_save(&self, params: &LutPreset) -> Result<LutPreset> {
        self.call("lut.preset.save", params).await
    }

    /// Small JPEG pictures of looks on a source, or on a test card, for a picker.
    pub async fn lut_preview(&self, params: &LutPreviewRequest) -> Result<LutPreviews> {
        self.call("lut.preview", params).await
    }

    /// Delete an imported LUT. The built in ones cannot be deleted.
    pub async fn lut_remove(&self, params: &LutNameRequest) -> Result<BTreeMap<String, Value>> {
        self.call("lut.remove", params).await
    }

    /// The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average.
    pub async fn machine_status(&self) -> Result<MachineStatus> {
        self.call("machine.status", &serde_json::json!({})).await
    }

    /// Transcode a library file to a web safe copy, in the background.
    pub async fn media_convert(&self, params: &NameRequest) -> Result<ConversionState> {
        self.call("media.convert", params).await
    }

    /// Make a folder in the media library, inside another when the name has a / in it.
    pub async fn media_folder_add(&self, params: &MediaFolderAddRequest) -> Result<BTreeMap<String, Value>> {
        self.call("media.folder.add", params).await
    }

    /// Every folder in the media library with how many files are in it, and every tag in use.
    pub async fn media_folder_list(&self) -> Result<MediaFolders> {
        self.call("media.folder.list", &serde_json::json!({})).await
    }

    /// Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow.
    pub async fn media_folder_move(&self, params: &MediaFolderMoveRequest) -> Result<MediaMoved> {
        self.call("media.folder.move", params).await
    }

    /// Remove a media folder, moving what is in it up a level or to the top first. No file is deleted.
    pub async fn media_folder_remove(&self, params: &MediaFolderRemoveRequest) -> Result<MediaMoved> {
        self.call("media.folder.remove", params).await
    }

    /// The clips in the library, with durations, whether each has audio, its folder and its tags. Narrow it by folder, tag or words.
    pub async fn media_list(&self, params: &MediaListRequest) -> Result<MediaListing> {
        self.call("media.list", params).await
    }

    /// Move library files into another folder, or rename one, on disk. Sources using them follow.
    pub async fn media_move(&self, params: &MediaMoveRequest) -> Result<MediaMoved> {
        self.call("media.move", params).await
    }

    /// Delete a library file and its converted copy. Refused while it is a live source.
    pub async fn media_remove(&self, params: &NameRequest) -> Result<BTreeMap<String, Value>> {
        self.call("media.remove", params).await
    }

    /// Change the tags of one library file or several: replace them, add some, or take some off.
    pub async fn media_tag(&self, params: &MediaTagRequest) -> Result<Vec<MediaTagged>> {
        self.call("media.tag", params).await
    }

    /// Stream a file into the library. HTTP only: the body is the file.
    pub async fn media_upload(&self) -> Result<BTreeMap<String, Value>> {
        self.call("media.upload", &serde_json::json!({})).await
    }

    /// Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token.
    pub async fn network_share(&self, params: &NetworkShareRequest) -> Result<RestartAnswer> {
        self.call("network.share", params).await
    }

    /// Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there.
    pub async fn node_discover(&self, params: &DiscoverRequest2) -> Result<DiscoverAnswer> {
        self.call("node.discover", params).await
    }

    /// Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires.
    pub async fn node_enrol(&self, params: &EnrolRequest) -> Result<BTreeMap<String, Value>> {
        self.call("node.enrol", params).await
    }

    /// One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting.
    pub async fn node_get(&self, params: &NodeName) -> Result<NodeView> {
        self.call("node.get", params).await
    }

    /// Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in.
    pub async fn node_list(&self) -> Result<NodeListing> {
        self.call("node.list", &serde_json::json!({})).await
    }

    /// Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again.
    pub async fn node_remove(&self, params: &NodeName) -> Result<BTreeMap<String, Value>> {
        self.call("node.remove", params).await
    }

    /// Send the programme to another destination. The encoder is shared, so adding one costs nothing on air.
    pub async fn output_add(&self, params: &AddOutputRequest) -> Result<OutputStatus> {
        self.call("output.add", params).await
    }

    /// One destination.
    pub async fn output_get(&self, params: &IdRequest) -> Result<OutputStatus> {
        self.call("output.get", params).await
    }

    /// Every destination, with its state, reconnect count and how much is buffered.
    pub async fn output_list(&self) -> Result<Vec<OutputStatus>> {
        self.call("output.list", &serde_json::json!({})).await
    }

    /// Drop and re-establish one destination's connection now, without waiting for its reconnect policy.
    pub async fn output_reconnect(&self, params: &IdRequest) -> Result<OutputStatus> {
        self.call("output.reconnect", params).await
    }

    /// Stop sending to a destination and forget it. Other outputs are unaffected.
    pub async fn output_remove(&self, params: &IdRequest) -> Result<BTreeMap<String, Value>> {
        self.call("output.remove", params).await
    }

    /// Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key.
    pub async fn output_set(&self, params: &SetOutputRequest) -> Result<OutputStatus> {
        self.call("output.set", params).await
    }

    /// Send to a stopped destination again, with the address and key it kept.
    pub async fn output_start(&self, params: &IdRequest) -> Result<OutputStatus> {
        self.call("output.start", params).await
    }

    /// Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end.
    pub async fn output_stop(&self, params: &IdRequest) -> Result<OutputStatus> {
        self.call("output.stop", params).await
    }

    /// Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused.
    pub async fn path_create(&self, params: &PathCreateRequest) -> Result<PathListing> {
        self.call("path.create", params).await
    }

    /// The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown.
    pub async fn path_list(&self, params: &PathListRequest) -> Result<PathListing> {
        self.call("path.list", params).await
    }

    /// The clock every pipeline is running against, and how far each one has got.
    pub async fn pipeline_clock(&self) -> Result<BTreeMap<String, Value>> {
        self.call("pipeline.clock", &serde_json::json!({})).await
    }

    /// One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them.
    pub async fn pipeline_dot(&self, params: &PipelineRequest) -> Result<PipelineDot> {
        self.call("pipeline.dot", params).await
    }

    /// How much delay one pipeline is carrying, and which stage put it there.
    pub async fn pipeline_latency(&self, params: &PipelineRequest) -> Result<BTreeMap<String, Value>> {
        self.call("pipeline.latency", params).await
    }

    /// Every pipeline running right now, by the name the other pipeline methods accept.
    pub async fn pipeline_list(&self) -> Result<BTreeMap<String, Value>> {
        self.call("pipeline.list", &serde_json::json!({})).await
    }

    /// Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is.
    pub async fn pipeline_queues(&self, params: &PipelineRequest) -> Result<BTreeMap<String, Value>> {
        self.call("pipeline.queues", params).await
    }

    /// Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied.
    pub async fn plugin_add(&self, params: &AddPluginRequest) -> Result<PluginRecord> {
        self.call("plugin.add", params).await
    }

    /// One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md.
    pub async fn plugin_describe(&self, params: &PluginName) -> Result<PluginDescription> {
        self.call("plugin.describe", params).await
    }

    /// Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again.
    pub async fn plugin_disable(&self, params: &PluginName) -> Result<PluginRecord> {
        self.call("plugin.disable", params).await
    }

    /// Turn a plugin back on. It registers what it declares and its instances start.
    pub async fn plugin_enable(&self, params: &PluginName) -> Result<PluginRecord> {
        self.call("plugin.enable", params).await
    }

    /// Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there.
    pub async fn plugin_gallery(&self, params: &GalleryRequest) -> Result<Gallery> {
        self.call("plugin.gallery", params).await
    }

    /// Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts.
    pub async fn plugin_list(&self) -> Result<PluginListing> {
        self.call("plugin.list", &serde_json::json!({})).await
    }

    /// Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each.
    pub async fn plugin_reload(&self, params: &PluginName) -> Result<PluginRecord> {
        self.call("plugin.reload", params).await
    }

    /// Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers.
    pub async fn plugin_remove(&self, params: &PluginName) -> Result<PluginRemoved> {
        self.call("plugin.remove", params).await
    }

    /// Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install.
    pub async fn plugin_search(&self, params: &SearchRequest) -> Result<SearchResults> {
        self.call("plugin.search", params).await
    }

    /// A plugin's settings as they stand, with its schema beside them.
    pub async fn plugin_settings_get(&self, params: &PluginName) -> Result<PluginSettings> {
        self.call("plugin.settings.get", params).await
    }

    /// Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back.
    pub async fn plugin_settings_set(&self, params: &SetSettingsRequest) -> Result<PluginSettings> {
        self.call("plugin.settings.set", params).await
    }

    /// Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second.
    pub async fn plugin_stats(&self) -> Result<StatsListing> {
        self.call("plugin.stats", &serde_json::json!({})).await
    }

    /// Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working.
    pub async fn plugin_update(&self, params: &UpdatePluginRequest) -> Result<PluginUpdated> {
        self.call("plugin.update", params).await
    }

    /// Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller.
    pub async fn presence_list(&self) -> Result<PresenceList> {
        self.call("presence.list", &serde_json::json!({})).await
    }

    /// Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air.
    pub async fn presence_set(&self, params: &PresenceSetRequest) -> Result<PresenceList> {
        self.call("presence.set", params).await
    }

    /// Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing.
    pub async fn preset_apply(&self, params: &ApplyRequest) -> Result<ApplyResult> {
        self.call("preset.apply", params).await
    }

    /// Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets.
    pub async fn preset_list(&self) -> Result<BTreeMap<String, Value>> {
        self.call("preset.list", &serde_json::json!({})).await
    }

    /// Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders.
    pub async fn preset_save(&self, params: &SaveRequest) -> Result<BTreeMap<String, Value>> {
        self.call("preset.save", params).await
    }

    /// Give up a raw frame socket. The socket goes when the last holder closes it.
    pub async fn preview_close(&self, params: &PreviewOpenRequest) -> Result<PreviewClosed> {
        self.call("preview.close", params).await
    }

    /// Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close.
    pub async fn preview_open(&self, params: &PreviewOpenRequest) -> Result<PreviewSocket> {
        self.call("preview.open", params).await
    }

    /// What is on air, the programme running time, and what revert would go back to.
    pub async fn program_get(&self) -> Result<ProgramState> {
        self.call("program.get", &serde_json::json!({})).await
    }

    /// One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders.
    pub async fn program_golive(&self, params: &GoLiveRequest) -> Result<GoLiveResult> {
        self.call("program.golive", params).await
    }

    /// The last hundred takes, newest first, with the token that asked for each.
    pub async fn program_history(&self, params: &HistoryRequest) -> Result<Vec<TakeRecord>> {
        self.call("program.history", params).await
    }

    /// The downstream keys on air, bottom first.
    pub async fn program_key_list(&self) -> Result<KeyListing> {
        self.call("program.key.list", &serde_json::json!({})).await
    }

    /// Put a scene on air as a downstream key, above whatever is taken, or take it off.
    pub async fn program_key_set(&self, params: &KeySetRequest) -> Result<KeyListing> {
        self.call("program.key.set", params).await
    }

    /// Take back to the shot before this one.
    pub async fn program_revert(&self) -> Result<ProgramState> {
        self.call("program.revert", &serde_json::json!({})).await
    }

    /// Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed.
    pub async fn program_take(&self, params: &TakeRequest) -> Result<ProgramState> {
        self.call("program.take", params).await
    }

    /// What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks.
    pub async fn program_thumbnail(&self, params: &ThumbnailRequest) -> Result<BTreeMap<String, Value>> {
        self.call("program.thumbnail", params).await
    }

    /// Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be.
    pub async fn program_transitions(&self) -> Result<TransitionCatalogue> {
        self.call("program.transitions", &serde_json::json!({})).await
    }

    /// This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets.
    pub async fn project_export(&self, params: &ExportRequest) -> Result<BTreeMap<String, Value>> {
        self.call("project.export", params).await
    }

    /// Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart.
    pub async fn project_import(&self, params: &ImportRequest) -> Result<Report> {
        self.call("project.import", params).await
    }

    /// The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look.
    pub async fn prompter_get(&self) -> Result<PrompterState> {
        self.call("prompter.get", &serde_json::json!({})).await
    }

    /// Put a script on the prompter, at the top and paused unless play is true.
    pub async fn prompter_load(&self, params: &LoadRequest) -> Result<PrompterState> {
        self.call("prompter.load", params).await
    }

    /// Stop the prompter where it is.
    pub async fn prompter_pause(&self) -> Result<PrompterState> {
        self.call("prompter.pause", &serde_json::json!({})).await
    }

    /// Start the prompter scrolling, at speed when given. From the end it starts again at the top.
    pub async fn prompter_play(&self, params: &PlayRequest) -> Result<PrompterState> {
        self.call("prompter.play", params).await
    }

    /// The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes.
    pub async fn prompter_rows(&self) -> Result<RowsAnswer> {
        self.call("prompter.rows", &serde_json::json!({})).await
    }

    /// One prompter script with its text.
    pub async fn prompter_script_get(&self, params: &ScriptIdRequest) -> Result<Script> {
        self.call("prompter.script.get", params).await
    }

    /// Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text.
    pub async fn prompter_script_list(&self) -> Result<ScriptList> {
        self.call("prompter.script.list", &serde_json::json!({})).await
    }

    /// Forget a prompter script. When it is on the prompter the screens go empty.
    pub async fn prompter_script_remove(&self, params: &ScriptIdRequest) -> Result<ScriptChanged> {
        self.call("prompter.script.remove", params).await
    }

    /// Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place.
    pub async fn prompter_script_save(&self, params: &ScriptSaveRequest) -> Result<Script> {
        self.call("prompter.script.save", params).await
    }

    /// Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by).
    pub async fn prompter_seek(&self, params: &SeekRequest) -> Result<PrompterState> {
        self.call("prompter.seek", params).await
    }

    /// Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes.
    pub async fn prompter_set(&self, params: &LookRequest) -> Result<PrompterState> {
        self.call("prompter.set", params).await
    }

    /// Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted.
    pub async fn prompter_speed(&self, params: &SpeedRequest) -> Result<PrompterState> {
        self.call("prompter.speed", params).await
    }

    /// What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals.
    pub async fn rendition_plan(&self, params: &PlanRequest) -> Result<PlanView> {
        self.call("rendition.plan", params).await
    }

    /// Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why.
    pub async fn rendition_presets(&self) -> Result<PresetsResult> {
        self.call("rendition.presets", &serde_json::json!({})).await
    }

    /// Forget a replay event. The recording it pointed at is not touched.
    pub async fn replay_event_delete(&self, params: &EventIdRequest) -> Result<EventIdRequest> {
        self.call("replay.event.delete", params).await
    }

    /// Every replay event, oldest first.
    pub async fn replay_event_list(&self) -> Result<EventList> {
        self.call("replay.event.list", &serde_json::json!({})).await
    }

    /// Give a replay event a name.
    pub async fn replay_event_rename(&self, params: &EventRenameRequest) -> Result<ReplayEvent> {
        self.call("replay.event.rename", params).await
    }

    /// Whether replay is on, each angle's buffer depth and size, and every event.
    pub async fn replay_get(&self) -> Result<ReplayStatus> {
        self.call("replay.get", &serde_json::json!({})).await
    }

    /// Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`.
    pub async fn replay_mark(&self, params: &MarkRequest) -> Result<ReplayEvent> {
        self.call("replay.mark", params).await
    }

    /// Play an event, or the last seconds of an angle, on a replay source, added if it is not there.
    pub async fn replay_play(&self, params: &PlayRequest2) -> Result<PlayStatus> {
        self.call("replay.play", params).await
    }

    /// Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again.
    pub async fn replay_save(&self, params: &SaveRequest2) -> Result<SaveStatus> {
        self.call("replay.save", params).await
    }

    /// Change a playing replay's angle or speed, from the frame it is on.
    pub async fn replay_set(&self, params: &ReplaySetRequest) -> Result<PlayStatus> {
        self.call("replay.set", params).await
    }

    /// Record these angles, each the last `seconds`. Called again, it changes them in place.
    pub async fn replay_start(&self, params: &ReplayConfig) -> Result<ReplayStatus> {
        self.call("replay.start", params).await
    }

    /// Stop recording, free every buffer and forget every event.
    pub async fn replay_stop(&self) -> Result<ReplayStatus> {
        self.call("replay.stop", &serde_json::json!({})).await
    }

    /// Make an empty scene, or one built from a set of sources.
    pub async fn scene_add(&self, params: &AddSceneRequest) -> Result<SceneView> {
        self.call("scene.add", params).await
    }

    /// Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still.
    pub async fn scene_apply_graphic(&self, params: &ApplyGraphicRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.apply_graphic", params).await
    }

    /// Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut.
    pub async fn scene_apply_layout(&self, params: &ApplyLayoutRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.apply_layout", params).await
    }

    /// A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera.
    pub async fn scene_create_from(&self, params: &CreateFromRequest) -> Result<CreateFromAnswer> {
        self.call("scene.create_from", params).await
    }

    /// A copy of a scene with new ids throughout, so editing the copy cannot touch the original.
    pub async fn scene_duplicate(&self, params: &DuplicateSceneRequest) -> Result<SceneView> {
        self.call("scene.duplicate", params).await
    }

    /// Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway.
    pub async fn scene_edit_apply(&self, params: &ApplyDraftRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.edit.apply", params).await
    }

    /// Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it.
    pub async fn scene_edit_begin(&self, params: &EditBeginRequest) -> Result<DraftRecord> {
        self.call("scene.edit.begin", params).await
    }

    /// Throw a draft away. The live document is untouched.
    pub async fn scene_edit_discard(&self, params: &DraftRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.edit.discard", params).await
    }

    /// The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody.
    pub async fn scene_export(&self, params: &ExportRequest2) -> Result<BTreeMap<String, Value>> {
        self.call("scene.export", params).await
    }

    /// One scene: its records and where every item actually lands on the canvas.
    pub async fn scene_get(&self, params: &SceneRequest) -> Result<SceneView> {
        self.call("scene.get", params).await
    }

    /// Every graphic template this core can place, with what each one takes.
    pub async fn scene_graphic_list(&self) -> Result<GraphicListing> {
        self.call("scene.graphic.list", &serde_json::json!({})).await
    }

    /// Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z.
    pub async fn scene_history_mark(&self, params: &MarkRequest2) -> Result<BTreeMap<String, Value>> {
        self.call("scene.history.mark", params).await
    }

    /// Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across.
    pub async fn scene_import(&self, params: &ImportRequest2) -> Result<ImportedReport> {
        self.call("scene.import", params).await
    }

    /// Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not.
    pub async fn scene_import_obs(&self, params: &ImportObsRequest) -> Result<ImportReport> {
        self.call("scene.import.obs", params).await
    }

    /// Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog.
    pub async fn scene_item_add(&self, params: &AddItemRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.add", params).await
    }

    /// Line items up on an edge: left, right, top, bottom, center-x or center-y.
    pub async fn scene_item_align(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.align", params).await
    }

    /// Lay items out in a grid of `cols` columns.
    pub async fn scene_item_arrange_grid(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.arrange_grid", params).await
    }

    /// Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it.
    pub async fn scene_item_bind(&self, params: &BindRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.bind", params).await
    }

    /// Copy an item into another scene. The copy keeps the transform and the filters and gets a new id.
    pub async fn scene_item_copy(&self, params: &MoveItemRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.copy", params).await
    }

    /// Put items over the whole canvas, filling it and letting the overflow go.
    pub async fn scene_item_cover_canvas(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.cover_canvas", params).await
    }

    /// Space items evenly between the two on the ends, horizontally or vertically.
    pub async fn scene_item_distribute(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.distribute", params).await
    }

    /// Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them.
    pub async fn scene_item_filter_add(&self, params: &AddItemFilterRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.filter.add", params).await
    }

    /// Take a filter off an item.
    pub async fn scene_item_filter_remove(&self, params: &ItemFilterRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.filter.remove", params).await
    }

    /// Change one of an item's filters, or turn it off without taking it out.
    pub async fn scene_item_filter_set(&self, params: &ItemFilterRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.filter.set", params).await
    }

    /// Put items over the whole canvas, keeping their aspect ratio inside it.
    pub async fn scene_item_fit_to_canvas(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.fit_to_canvas", params).await
    }

    /// Put items into a group. The picture does not change.
    pub async fn scene_item_group(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.group", params).await
    }

    /// Make items the same size as another one.
    pub async fn scene_item_match_size(&self, params: &ItemsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.match_size", params).await
    }

    /// Move an item to another scene, keeping its transform and filters.
    pub async fn scene_item_move(&self, params: &MoveItemRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.move", params).await
    }

    /// Take an item off a scene.
    pub async fn scene_item_remove(&self, params: &ItemRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.remove", params).await
    }

    /// Move an item up or down the stack, between two named neighbours.
    pub async fn scene_item_reorder(&self, params: &ReorderRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.reorder", params).await
    }

    /// What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from.
    pub async fn scene_item_schema(&self, params: &ItemSchemaRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.schema", params).await
    }

    /// Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time.
    pub async fn scene_item_set(&self, params: &SetItemRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.set", params).await
    }

    /// Take a group apart, leaving every child exactly where it looked.
    pub async fn scene_item_ungroup(&self, params: &ItemRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.item.ungroup", params).await
    }

    /// Read one scene's geometry, to paste onto another.
    pub async fn scene_layout_copy(&self, params: &SceneRequest) -> Result<Layout> {
        self.call("scene.layout.copy", params).await
    }

    /// The layouts that ship with the core, with the parameters each one takes.
    pub async fn scene_layout_list(&self) -> Result<LayoutListing> {
        self.call("scene.layout.list", &serde_json::json!({})).await
    }

    /// Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone.
    pub async fn scene_layout_paste(&self, params: &LayoutClipboardRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.layout.paste", params).await
    }

    /// Every scene in the collection, with how many items it has, the sources it draws and whether it is armed.
    pub async fn scene_list(&self) -> Result<SceneListing> {
        self.call("scene.list", &serde_json::json!({})).await
    }

    /// The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it.
    pub async fn scene_params_get(&self) -> Result<BTreeMap<String, Value>> {
        self.call("scene.params.get", &serde_json::json!({})).await
    }

    /// Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it.
    pub async fn scene_params_set(&self, params: &ParamsRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.params.set", params).await
    }

    /// A still of the armed scene as base64 JPEG, the floor every client has.
    pub async fn scene_preview_frame(&self, params: &PreviewFrameRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.preview.frame", params).await
    }

    /// Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client.
    pub async fn scene_preview_set(&self, params: &PreviewRequest) -> Result<BTreeMap<String, Value>> {
        self.call("scene.preview.set", params).await
    }

    /// Put back what your undo took away.
    pub async fn scene_redo(&self, params: &HistoryRequest2) -> Result<HistoryStep> {
        self.call("scene.redo", params).await
    }

    /// Delete a scene. What is on air is not touched.
    pub async fn scene_remove(&self, params: &SceneRequest) -> Result<SceneRemoved> {
        self.call("scene.remove", params).await
    }

    /// Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones.
    pub async fn scene_rename(&self, params: &RenameSceneRequest) -> Result<SceneView> {
        self.call("scene.rename", params).await
    }

    /// Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since.
    pub async fn scene_transaction_abort(&self) -> Result<BTreeMap<String, Value>> {
        self.call("scene.transaction.abort", &serde_json::json!({})).await
    }

    /// Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile.
    pub async fn scene_transaction_begin(&self) -> Result<BTreeMap<String, Value>> {
        self.call("scene.transaction.begin", &serde_json::json!({})).await
    }

    /// Apply the batch.
    pub async fn scene_transaction_commit(&self) -> Result<BTreeMap<String, Value>> {
        self.call("scene.transaction.commit", &serde_json::json!({})).await
    }

    /// Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step.
    pub async fn scene_undo(&self, params: &HistoryRequest2) -> Result<HistoryStep> {
        self.call("scene.undo", params).await
    }

    /// Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done.
    pub async fn scene_validate(&self, params: &ValidateRequest) -> Result<Validation> {
        self.call("scene.validate", params).await
    }

    /// Where one piece stands, without starting anything.
    pub async fn setup_get(&self, params: &SetupRequest2) -> Result<SetupStatus> {
        self.call("setup.get", params).await
    }

    /// Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries.
    pub async fn setup_list(&self) -> Result<Vec<SetupStatus>> {
        self.call("setup.list", &serde_json::json!({})).await
    }

    /// Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready.
    pub async fn setup_start(&self, params: &SetupRequest2) -> Result<SetupStatus> {
        self.call("setup.start", params).await
    }

    /// Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file.
    pub async fn sfx_import(&self, params: &SfxImportRequest) -> Result<SfxPadReply> {
        self.call("sfx.import", params).await
    }

    /// Every sound pad, with its label, gain, bus and key, and the plays sounding now.
    pub async fn sfx_list(&self) -> Result<SfxList> {
        self.call("sfx.list", &serde_json::json!({})).await
    }

    /// Fire a pad once into the programme mix, or its bus. Several can sound at once.
    pub async fn sfx_play(&self, params: &SfxPlayRequest) -> Result<SfxPlaying> {
        self.call("sfx.play", params).await
    }

    /// Delete a pad and its file, stopping any play of it first.
    pub async fn sfx_remove(&self, params: &SfxNameRequest) -> Result<SfxPadReply> {
        self.call("sfx.remove", params).await
    }

    /// Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it.
    pub async fn sfx_set(&self, params: &SfxSetRequest) -> Result<SfxPadReply> {
        self.call("sfx.set", params).await
    }

    /// Stop one play by id, every play of a pad by name, or with neither every pad sounding.
    pub async fn sfx_stop(&self, params: &SfxStopRequest) -> Result<SfxStopped> {
        self.call("sfx.stop", params).await
    }

    /// Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file.
    pub async fn show_add(&self, params: &ShowAddRequest) -> Result<Show> {
        self.call("show.add", params).await
    }

    /// Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all.
    pub async fn show_add_many(&self, params: &ShowAddManyRequest) -> Result<ShowAddManyResult> {
        self.call("show.add_many", params).await
    }

    /// Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back.
    pub async fn show_close(&self, params: &ShowCloseRequest) -> Result<Show> {
        self.call("show.close", params).await
    }

    /// Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none.
    pub async fn show_list(&self) -> Result<ShowList> {
        self.call("show.list", &serde_json::json!({})).await
    }

    /// Put a closed show back in the tab row. One that closing stopped starts again.
    pub async fn show_open(&self, params: &IdRequest) -> Result<Show> {
        self.call("show.open", params).await
    }

    /// Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only.
    pub async fn show_output_add(&self, params: &ShowOutputAddRequest) -> Result<Show> {
        self.call("show.output.add", params).await
    }

    /// Stop one output of a show without compositing and forget it, key and all.
    pub async fn show_output_remove(&self, params: &ShowOutputRemoveRequest) -> Result<Show> {
        self.call("show.output.remove", params).await
    }

    /// Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition.
    pub async fn show_output_set(&self, params: &ShowOutputSetRequest) -> Result<Show> {
        self.call("show.output.set", params).await
    }

    /// Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with.
    pub async fn show_remove(&self, params: &IdRequest) -> Result<ShowRemoved> {
        self.call("show.remove", params).await
    }

    /// Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go.
    pub async fn show_remove_many(&self, params: &ShowRemoveManyRequest) -> Result<ShowRemoveManyResult> {
        self.call("show.remove_many", params).await
    }

    /// Give a show another name. Its id stays.
    pub async fn show_rename(&self, params: &ShowRenameRequest) -> Result<Show> {
        self.call("show.rename", params).await
    }

    /// Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done.
    pub async fn show_set(&self, params: &ShowSetRequest) -> Result<ShowSetResult> {
        self.call("show.set", params).await
    }

    /// Start a stopped or failed show.
    pub async fn show_start(&self, params: &IdRequest) -> Result<Show> {
        self.call("show.start", params).await
    }

    /// Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs.
    pub async fn show_stats(&self, params: &ShowStatsRequest) -> Result<ShowStatsList> {
        self.call("show.stats", params).await
    }

    /// Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start.
    pub async fn show_stop(&self, params: &IdRequest) -> Result<Show> {
        self.call("show.stop", params).await
    }

    /// One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic.
    pub async fn snapshot_get(&self, params: &SnapshotRequest) -> Result<BTreeMap<String, Value>> {
        self.call("snapshot.get", params).await
    }

    /// Add a source while the mixer runs. Answers with the id it got and the whole source record.
    pub async fn source_add(&self, params: &AddSourceRequest) -> Result<SourceStatus> {
        self.call("source.add", params).await
    }

    /// Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it.
    pub async fn source_audio_set(&self, params: &AudioSetParams) -> Result<SourceAudioState> {
        self.call("source.audio.set", params).await
    }

    /// Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture.
    pub async fn source_backup_return(&self, params: &BackupRequest) -> Result<SourceStatus> {
        self.call("source.backup.return", params).await
    }

    /// Keep the backup on even once the source is back, until source.backup.return.
    pub async fn source_backup_stay(&self, params: &BackupRequest) -> Result<SourceStatus> {
        self.call("source.backup.stay", params).await
    }

    /// Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off.
    pub async fn source_duplicate(&self, params: &DuplicateSourceRequest) -> Result<SourceStatus> {
        self.call("source.duplicate", params).await
    }

    /// One source. Refused with the ids that exist when there is no such source.
    pub async fn source_get(&self, params: &IdRequest) -> Result<SourceStatus> {
        self.call("source.get", params).await
    }

    /// Put sources in a tray folder. A tag for finding things, not a group on the canvas.
    pub async fn source_group(&self, params: &GroupSourcesRequest) -> Result<BTreeMap<String, Value>> {
        self.call("source.group", params).await
    }

    /// The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of.
    pub async fn source_key_color(&self, params: &KeyColorRequest) -> Result<KeyColor> {
        self.call("source.key_color", params).await
    }

    /// Every source, with its state, whether it has video and audio, and its fader.
    pub async fn source_list(&self) -> Result<Vec<SourceStatus>> {
        self.call("source.list", &serde_json::json!({})).await
    }

    /// Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about.
    pub async fn source_missing(&self, params: &MissingRequest) -> Result<Vec<MissingSource>> {
        self.call("source.missing", params).await
    }

    /// Take a source's backup away. If the backup is on now, the source is drawn as itself again at once.
    pub async fn source_on_loss_clear(&self, params: &IdRequest) -> Result<SourceStatus> {
        self.call("source.on_loss.clear", params).await
    }

    /// Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`.
    pub async fn source_on_loss_set(&self, params: &SetOnLossRequest) -> Result<SourceStatus> {
        self.call("source.on_loss.set", params).await
    }

    /// Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted.
    pub async fn source_page_input(&self, params: &PageInputRequest) -> Result<PageInputResult> {
        self.call("source.page.input", params).await
    }

    /// Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there.
    pub async fn source_page_navigate(&self, params: &PageNavigateRequest) -> Result<PageNavigateResult> {
        self.call("source.page.navigate", params).await
    }

    /// Remove a source. If it is on programme the mixer cuts to the slate first.
    pub async fn source_remove(&self, params: &IdRequest) -> Result<BTreeMap<String, Value>> {
        self.call("source.remove", params).await
    }

    /// Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore.
    pub async fn source_restart(&self, params: &IdRequest) -> Result<SourceStatus> {
        self.call("source.restart", params).await
    }

    /// Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts.
    pub async fn source_restore(&self, params: &IdRequest) -> Result<SourceStatus> {
        self.call("source.restore", params).await
    }

    /// Move a seekable source to a position. Answers with where it actually landed.
    pub async fn source_seek(&self, params: &SeekParams) -> Result<SourcePositionState> {
        self.call("source.seek", params).await
    }

    /// Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap.
    pub async fn source_set(&self, params: &SetSourceRequest) -> Result<SourceStatus> {
        self.call("source.set", params).await
    }

    /// Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet.
    pub async fn task_cancel(&self, params: &TaskRequest) -> Result<BTreeMap<String, Value>> {
        self.call("task.cancel", params).await
    }

    /// How a piece of long running work is getting on, and its answer once it has one.
    pub async fn task_get(&self, params: &TaskRequest) -> Result<TaskView> {
        self.call("task.get", params).await
    }

    /// Every background job this core knows about, newest first.
    pub async fn task_list(&self) -> Result<Vec<TaskView>> {
        self.call("task.list", &serde_json::json!({})).await
    }

    /// Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing.
    pub async fn template_check(&self, params: &TemplateCheckRequest) -> Result<TemplateChecked> {
        self.call("template.check", params).await
    }

    /// A running graphic's fields: each one's label, type, default and what it shows now.
    pub async fn template_fields(&self, params: &TemplateFieldsRequest) -> Result<TemplateFields> {
        self.call("template.fields", params).await
    }

    /// One template, with its SVG or HTML as written.
    pub async fn template_get(&self, params: &TemplateGetRequest) -> Result<TemplateDoc> {
        self.call("template.get", params).await
    }

    /// The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields.
    pub async fn template_list(&self) -> Result<TemplateList> {
        self.call("template.list", &serde_json::json!({})).await
    }

    /// Check an SVG or HTML template and write it into the media library.
    pub async fn template_save(&self, params: &TemplateSaveRequest) -> Result<TemplateSaved> {
        self.call("template.save", params).await
    }

    /// Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in.
    pub async fn token_create(&self, params: &TokenCreateRequest) -> Result<TokenCreated> {
        self.call("token.create", params).await
    }

    /// Every device token: its id, label, scope and when it was made. Never a secret.
    pub async fn token_list(&self) -> Result<TokenList> {
        self.call("token.list", &serde_json::json!({})).await
    }

    /// Take a device token back. The device's next call is refused, including on a connection it already has open.
    pub async fn token_revoke(&self, params: &TokenRevokeRequest) -> Result<TokenRevoked> {
        self.call("token.revoke", params).await
    }

    /// Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it.
    pub async fn tool_call(&self, params: &ToolCallRequest) -> Result<BTreeMap<String, Value>> {
        self.call("tool.call", params).await
    }

    /// The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none.
    pub async fn ui_style_get(&self) -> Result<UiStyle> {
        self.call("ui.style.get", &serde_json::json!({})).await
    }

    /// Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was.
    pub async fn ui_style_set(&self, params: &UiStyleSetRequest) -> Result<UiStyle> {
        self.call("ui.style.set", params).await
    }

    /// Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token.
    pub async fn user_add(&self, params: &UserAddRequest) -> Result<UserChanged> {
        self.call("user.add", params).await
    }

    /// Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password.
    pub async fn user_list(&self) -> Result<UserList> {
        self.call("user.list", &serde_json::json!({})).await
    }

    /// Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain.
    pub async fn user_remove(&self, params: &UserNameRequest) -> Result<UserChanged> {
        self.call("user.remove", params).await
    }

    /// Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out.
    pub async fn user_reset_password(&self, params: &UserPasswordRequest) -> Result<UserChanged> {
        self.call("user.reset_password", params).await
    }

    /// The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen.
    pub async fn user_sessions(&self, params: &UserSessionsRequest) -> Result<SessionList> {
        self.call("user.sessions", params).await
    }

    /// End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call.
    pub async fn user_sign_out(&self, params: &UserSignOutRequest) -> Result<SignedOut> {
        self.call("user.sign_out", params).await
    }

    /// Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role.
    pub async fn user_update(&self, params: &UserUpdateRequest) -> Result<UserChanged> {
        self.call("user.update", params).await
    }

    /// This show's health (its state and alarms, null in the first second) and the thresholds they are judged by.
    pub async fn vitals_get(&self) -> Result<BTreeMap<String, Value>> {
        self.call("vitals.get", &serde_json::json!({})).await
    }

    /// Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second.
    pub async fn vitals_set(&self, params: &VitalsConfig) -> Result<BTreeMap<String, Value>> {
        self.call("vitals.set", params).await
    }

}
