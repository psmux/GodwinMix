//! The sound pad: one shot sounds fired into the programme mix or a bus.
//!
//! * [`library`] keeps the pads on disk, with the install.
//! * [`clip`] reads a pad's file once into raw audio at the programme format.
//! * [`play`] is one play in the pipeline: an `appsrc` on an audiomixer pad,
//!   built when the pad is fired and taken out when it ends or is stopped.
//!
//! The mixer's half is `mixer::sfx_desk`, which owns the plays and answers
//! [`SfxCall`]s off the command queue.

pub mod clip;
pub mod library;
pub mod play;

use godwinmix_protocol::sfx::SfxPlaying;
use std::sync::Arc;

/// One call on the plays.
pub enum SfxCall {
    /// Play a clip once. `bus` is None for the programme mix.
    Play { pad: String, bus: Option<String>, clip: Arc<clip::Clip>, volume: f64 },
    /// Stop plays: one by id, every play of a pad, or all of them.
    Stop { name: Option<String>, id: Option<String> },
    /// What is playing.
    List,
    /// A play has been heard to its end. Sent by the mixer's own timer.
    Ended(String),
}

/// What an [`SfxCall`] answers.
#[derive(Debug, Clone, Default)]
pub struct SfxAnswer {
    pub playing: Vec<SfxPlaying>,
    /// For a play, the one just started; for a stop, the ids cut.
    pub started: Option<SfxPlaying>,
    pub stopped: Vec<String>,
    /// The programme's audio format, which a pad's file is read into.
    pub caps: Option<gstreamer::Caps>,
}

/// dB to the linear gain an audiomixer pad's `volume` takes (0 to 10).
pub fn volume_of(db: f64) -> f64 {
    10f64.powf(db / 20.0).clamp(0.0, 10.0)
}
