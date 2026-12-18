//! A watch link's WebRTC and fast mode viewers, beside its HLS: the frames
//! the packager reads off the relay are handed, as they are, to a
//! [`Live`] pipeline that is built when the first such viewer asks.
//!
//! ```text
//!   relay ──► feed thread ──► HLS session (always)
//!                        └──► Slot ──► Live, while somebody watches this way
//! ```
//!
//! The slot keeps the stream's newest headers, so a viewer can be answered
//! at once, and drops the pipeline once nobody has watched it for
//! [`LINGER`]. While there is no pipeline it also keeps the picture since
//! the newest keyframe (`Gop`), and hands it to a pipeline it builds, so the
//! first fast mode viewer draws a picture at once instead of waiting for
//! the encoder's next keyframe. A new header (the encoder changed its settings) drops it too:
//! its viewers reconnect to one built for the new stream.

use super::caps::Read;
use super::flv::{Kind, Tag};
use godwinmix_core::whep::live::Live;
use godwinmix_core::whep::params::WhepParams;
use gstreamer as gst;
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long a pipeline nobody watches is kept, for the viewer who comes
/// back after a dropped connection.
pub const LINGER: Duration = Duration::from_secs(60);
/// The most WebRTC viewers one watch link takes. Each costs an encrypted
/// session, so a bigger audience belongs on HLS.
pub const MAX_VIEWERS: u32 = 50;

/// The station lets viewers in with the link's own key before a request
/// reaches this process, so the pipeline's server is given none that
/// could match.
const NO_KEY: &str = "\u{0}let-in-by-the-station";

#[derive(Default)]
struct Heads {
    video: Option<gst::Caps>,
    audio: Option<gst::Caps>,
}

pub struct Slot {
    id: String,
    heads: Mutex<Heads>,
    gop: Mutex<super::live_gop::Gop>,
    live: Mutex<Option<Arc<Live>>>,
    looked: Mutex<Instant>,
}

impl Slot {
    pub fn new(id: &str) -> Arc<Slot> {
        let id = id.to_string();
        Arc::new(Slot { id, heads: Mutex::default(), gop: Mutex::default(), live: Mutex::default(), looked: Mutex::new(Instant::now()) })
    }

    /// A header from the feed. Only the first sound track is carried.
    pub fn header(&self, kind: Kind, track: u8, caps: &gst::Caps) {
        let mut heads = self.heads.lock();
        let slot = match kind {
            Kind::Video => &mut heads.video,
            Kind::Audio if track == 0 || heads.audio.is_none() => &mut heads.audio,
            _ => return,
        };
        if slot.as_ref() == Some(caps) {
            return;
        }
        *slot = Some(caps.clone());
        drop(heads);
        // Frames under the old header cannot be decoded under the new one.
        self.gop.lock().clear();
        let gone = self.live.lock().take();
        drop(gone);
    }

    /// A frame from the feed, to the pipeline if there is one.
    pub fn frame(&self, tag: &Tag, read: &Read) {
        let Read::Frame { skip, key, .. } = *read else { return };
        // The keyframe group's lock first, as in `live`, so no frame falls
        // between the group a new pipeline is handed and the pipeline.
        let mut gop = self.gop.lock();
        let live = self.live.lock().clone();
        let Some(live) = live else {
            if tag.kind == Kind::Video {
                gop.keep(&tag.body, skip, key);
            }
            return;
        };
        drop(gop);
        let Some(body) = tag.body.get(skip..) else { return };
        match tag.kind {
            Kind::Video => live.video(body, key),
            Kind::Audio if tag.track == 0 => live.audio(body),
            _ => {}
        }
        self.tidy(&live);
    }

    /// Once a second: drop a pipeline nobody watches, or one that failed.
    fn tidy(&self, live: &Live) {
        let mut looked = self.looked.lock();
        if looked.elapsed() < Duration::from_secs(1) {
            return;
        }
        *looked = Instant::now();
        drop(looked);
        let failed = live.failure();
        if let Some(why) = &failed {
            tracing::warn!(link = %self.id, error = %why, "a watch link's WebRTC pipeline failed; the next viewer builds it again");
        }
        if failed.is_some() || live.idle() > LINGER {
            let gone = self.live.lock().take();
            drop(gone);
        }
    }

    /// The pipeline, built now if nobody has asked for one yet.
    pub fn live(&self) -> Result<Arc<Live>, String> {
        let mut gop = self.gop.lock();
        let mut live = self.live.lock();
        if let Some(l) = live.as_ref() {
            return Ok(l.clone());
        }
        let heads = self.heads.lock();
        let Some(video) = heads.video.as_ref() else {
            return Err("the channel is not live yet: nothing has come from its encoder. Try again once it is.".into());
        };
        let params = WhepParams { max_viewers: MAX_VIEWERS, ..WhepParams::default() };
        let made = Live::start(&self.id, video, heads.audio.as_ref(), params, NO_KEY.into()).map_err(|e| format!("{e:#}"))?;
        let made = Arc::new(made);
        // The picture since the newest keyframe, so a decoder can start now.
        for (body, key) in gop.take() {
            made.video(&body, key);
        }
        *live = Some(made.clone());
        Ok(made)
    }

    /// The pipeline if one is running, without building one.
    pub fn current(&self) -> Option<Arc<Live>> {
        self.live.lock().clone()
    }

    /// WebRTC and fast mode viewers now.
    pub fn viewers(&self) -> usize {
        self.live.lock().as_ref().map_or(0, |l| l.viewers())
    }
}
