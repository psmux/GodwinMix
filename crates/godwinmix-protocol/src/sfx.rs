//! The sound pad: short audio files an operator fires into the programme.
//!
//! A pad is a file kept in the library's `sfx/` folder with a label, a gain
//! and, if wanted, a bus and a key. `sfx.play` plays it once into the
//! programme mix (or the pad's bus), several can play over each other, and
//! `sfx.stop` cuts one or all. Nothing is in the pipeline while no pad is
//! playing. `docs/how-to/sound-pad.md` walks through it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The file types a pad can be imported from.
pub const SFX_FORMATS: &[&str] = &["wav", "mp3", "ogg", "flac", "m4a"];

/// One pad.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxPad {
    /// A slug: `applause`, `door-bell`.
    pub name: String,
    /// What the button says.
    pub label: String,
    /// The file in the library's `sfx/` folder.
    pub file: String,
    /// Gain in dB, -60 to 12. 0 plays the file as it is.
    #[serde(default)]
    pub gain_db: f64,
    /// The audio bus it plays into. Left out, it plays into the programme mix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    /// A key the UI fires it with, as a `KeyboardEvent.key` name: `F5`, `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
    /// How long the file plays, once it has been read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

/// One pad that is playing now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SfxPlaying {
    /// This one play: the pad's name and a count, `applause-3`.
    pub id: String,
    pub pad: String,
    /// The bus it plays into, or none for the programme mix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    pub duration_ms: u64,
}

/// What `sfx.list` answers.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxList {
    pub pads: Vec<SfxPad>,
    pub playing: Vec<SfxPlaying>,
    /// The file types `sfx.import` takes.
    pub formats: Vec<String>,
}

/// Import a file into a new pad, or replace the file of a pad of that name.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxImportRequest {
    /// A path on the mixer's machine, or a file name in the media library.
    pub path: String,
    /// The pad's slug. Made from the label or the file name when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
}

/// Change a pad in place. Only what is named moves; an empty `bus` or
/// `hotkey` clears it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxSetRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hotkey: Option<String>,
}

/// One pad by name.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxNameRequest {
    pub name: String,
}

/// Fire a pad once.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxPlayRequest {
    pub name: String,
    /// Play into this bus this time instead of the pad's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    /// Gain in dB for this play instead of the pad's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain_db: Option<f64>,
}

/// Stop plays. With neither field, every pad that is playing stops.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxStopRequest {
    /// Every play of this pad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// One play, by the id `sfx.play` answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// What `sfx.stop` answers: the ids of the plays that were cut.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxStopped {
    pub stopped: Vec<String>,
}

/// What `sfx.import` and `sfx.set` answer.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
pub struct SfxPadReply {
    pub pad: SfxPad,
}

/// The lowest and highest gain a pad takes, in dB.
pub const SFX_GAIN_RANGE: (f64, f64) = (-60.0, 12.0);
