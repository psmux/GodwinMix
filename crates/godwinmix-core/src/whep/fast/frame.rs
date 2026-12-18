//! One frame as the fast mode puts it on the wire, and the shape of the
//! stream a browser sets its decoders up for.

use bytes::{BufMut, Bytes, BytesMut};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

pub const VIDEO: u8 = 1;
pub const AUDIO: u8 = 2;
pub const HEADER: usize = 18;
/// How many frames a viewer may have waiting before it skips to a keyframe:
/// over three seconds at 60 frames and 100 Opus packets a second. The page
/// skips ahead itself long before this; this is for a viewer that stalled.
pub const QUEUE: usize = 600;
/// The most frames kept for a joining viewer. A stream with keyframes further
/// apart than this starts its new viewers at the next keyframe instead.
pub const GOP_LIMIT: usize = 900;

/// Microseconds since 1970 on this machine's clock.
pub fn wall_us() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_micros() as u64).unwrap_or(0)
}

/// One frame as it goes on the wire.
#[derive(Debug, Clone)]
pub struct Frame {
    pub kind: u8,
    pub key: bool,
    pub wire: Bytes,
}

impl Frame {
    pub fn new(kind: u8, key: bool, pts_us: u64, wall_us: u64, data: &[u8]) -> Frame {
        let mut b = BytesMut::with_capacity(HEADER + data.len());
        b.put_u8(kind);
        b.put_u8(u8::from(key));
        b.put_u64(pts_us);
        b.put_u64(wall_us);
        b.put_slice(data);
        Frame { kind, key, wire: b.freeze() }
    }
}

/// What the browser needs to set its decoders up.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shape {
/// The WebCodecs codec string, `avc1.64001f` and the like.
    pub video: Option<String>,
    pub width: u32,
    pub height: u32,
    pub audio: bool,
}

impl Shape {
    /// The first message a viewer gets: the codecs to set up, and this
    /// machine's clock for the delay the page shows.
    pub fn hello(&self) -> Value {
        let audio = self.audio.then(|| json!({ "codec": "opus", "sample_rate": 48_000, "channels": 2 }));
        json!({
            "type": "hello",
            "video": self.video.as_ref().map(|c| json!({ "codec": c, "width": self.width, "height": self.height })),
            "audio": audio,
            "server_us": wall_us(),
        })
    }
}
