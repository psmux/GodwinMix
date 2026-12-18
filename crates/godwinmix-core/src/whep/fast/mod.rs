//! Fast mode: the encoded frames a WHEP output already has, pushed to a
//! browser over a WebSocket and decoded there with WebCodecs, with no jitter
//! buffer between the network and the screen.
//!
//! ```text
//!   video tee ──► appsink ──┐
//!                           ├──► Hub ──► one bounded queue per viewer ──► WebSocket
//!   Opus tee  ──► appsink ──┘     (keeps the frames since the last keyframe)
//! ```
//!
//! Nothing is encoded again: the hub reads the same parsed video and the same
//! Opus a WebRTC viewer's payloader reads, and every viewer shares one copy
//! of each frame. A new viewer starts on the newest keyframe: it is handed
//! the frames since that keyframe at once, decodes them and draws the last.
//! A viewer whose queue fills is dropped to the next keyframe instead of
//! being held up or holding anybody up.
//!
//! On the wire a frame is one binary message: a header of [`HEADER`] bytes,
//! then the frame. The header is the kind (1 video, 2 audio), flags (bit 0
//! keyframe), the presentation time in microseconds and the server's wall
//! clock in microseconds when the frame reached the hub, both big endian.

mod annexb;
mod frame;
pub mod tap;

pub use annexb::{codec_of, nals};
pub use frame::*;

use parking_lot::Mutex;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::mpsc;

struct Viewer {
    id: u64,
    tx: mpsc::Sender<Arc<Frame>>,
    /// Skipping everything until the next keyframe.
    waiting: bool,
}

#[derive(Default)]
struct Inner {
    gop: Vec<Arc<Frame>>,
    viewers: Vec<Viewer>,
    shape: Shape,
    next: u64,
    skipped: u64,
}

/// Asks the encoder behind a hub for a keyframe now.
type AskKey = Box<dyn Fn() + Send + Sync>;

/// One output's Fast viewers and the frames they are handed.
#[derive(Default)]
pub struct Hub {
    inner: Mutex<Inner>,
    ask_key: Mutex<Option<AskKey>>,
}

impl Hub {
    pub fn new() -> Arc<Hub> {
        Arc::new(Hub::default())
    }

    /// Hand a frame on. Never waits: called on a streaming thread.
    pub fn push(&self, frame: Frame) {
        let frame = Arc::new(frame);
        let mut inner = self.inner.lock();
        if frame.kind == VIDEO {
            if frame.key {
                inner.gop.clear();
                if inner.shape.video.is_none() {
                    inner.shape.video = codec_of(&frame.wire[HEADER..]);
                }
            }
            if inner.gop.len() >= GOP_LIMIT {
                inner.gop.clear();
            }
        }
        if !inner.gop.is_empty() || (frame.kind == VIDEO && frame.key) {
            inner.gop.push(frame.clone());
        }
        let mut skipped = 0;
        inner.viewers.retain_mut(|v| {
            if v.waiting && !(frame.kind == VIDEO && frame.key) {
                return !v.tx.is_closed();
            }
            v.waiting = false;
            if v.tx.max_capacity() - v.tx.capacity() > QUEUE {
                v.waiting = true;
                skipped += 1;
                return true;
            }
            match v.tx.try_send(frame.clone()) {
                Ok(()) => true,
                Err(mpsc::error::TrySendError::Full(_)) => {
                    v.waiting = true;
                    skipped += 1;
                    true
                }
                Err(mpsc::error::TrySendError::Closed(_)) => false,
            }
        });
        inner.skipped += skipped;
    }

    /// A new viewer: its id and the queue its frames arrive on, the frames
    /// since the newest keyframe already in it.
    pub fn join(&self) -> (u64, mpsc::Receiver<Arc<Frame>>) {
        let (tx, rx) = mpsc::channel(QUEUE + GOP_LIMIT);
        let mut inner = self.inner.lock();
        inner.next += 1;
        let id = inner.next;
        let mut waiting = inner.gop.is_empty();
        for f in &inner.gop {
            if tx.try_send(f.clone()).is_err() {
                waiting = true;
                break;
            }
        }
        inner.viewers.push(Viewer { id, tx, waiting });
        drop(inner);
        // No keyframe to start from: ask the encoder for one rather than
        // leave the viewer waiting up to a keyframe interval.
        if waiting {
            if let Some(ask) = self.ask_key.lock().as_ref() {
                ask();
            }
        }
        (id, rx)
    }

    /// How to ask the encoder for a keyframe, for a viewer who joins with
    /// none kept. An encoder that cannot be asked leaves it unset.
    pub fn on_no_keyframe(&self, ask: impl Fn() + Send + Sync + 'static) {
        *self.ask_key.lock() = Some(Box::new(ask));
    }

    /// The viewer asked to skip to the next keyframe: it fell behind.
    pub fn skip(&self, id: u64) {
        if let Some(v) = self.inner.lock().viewers.iter_mut().find(|v| v.id == id) {
            v.waiting = true;
        }
    }

    pub fn leave(&self, id: u64) {
        self.inner.lock().viewers.retain(|v| v.id != id);
    }

    pub fn viewers(&self) -> usize {
        self.inner.lock().viewers.iter().filter(|v| !v.tx.is_closed()).count()
    }

    /// How many times a viewer was dropped to a keyframe for being slow.
    pub fn skipped(&self) -> u64 {
        self.inner.lock().skipped
    }

    pub fn set_size(&self, width: u32, height: u32) {
        let mut inner = self.inner.lock();
        inner.shape.width = width;
        inner.shape.height = height;
    }

    pub fn set_audio(&self, on: bool) {
        self.inner.lock().shape.audio = on;
    }

    /// Forget the stream's codec: the caps moved.
    pub fn reset(&self) {
        let mut inner = self.inner.lock();
        inner.gop.clear();
        inner.shape.video = None;
        for v in &mut inner.viewers {
            v.waiting = true;
        }
    }

    pub fn shape(&self) -> Shape {
        self.inner.lock().shape.clone()
    }

    /// The first message a viewer gets.
    pub fn hello(&self) -> Value {
        self.shape().hello()
    }
}

#[cfg(test)]
mod tests;
