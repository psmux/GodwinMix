//! One HLS output of a direct show: a thread of its own that reads the
//! show's stream (or the rendition it asked for) off the relay and hands
//! each frame to its session's pipeline.
//!
//! ```text
//!   waiting ──relay and stream known──► connecting ──first segment──► live
//!                                           ▲                          │
//!                                           └─ lost, after 1 to 16 s ◄─┘
//!   a sound codec MP4 does not carry ──► failed, looked at again every 5 s
//! ```
//!
//! The thread is the only thing that waits: on its socket, and on a stop
//! flag between reads. Nothing here runs on a GStreamer streaming thread or
//! a bus handler. A packager that fails costs its own output only, and one
//! that takes the whole process down costs the HLS outputs of direct shows
//! and nothing else: the station starts the process again.

use super::board::Board;
use super::feed::{session, Shared};
use super::rung::Zero;
use super::flv;
use super::tracks::Sound;
use super::wire::{Rung, Source};
use godwinmix_core::hls::Stream;
use godwinmix_protocol::destination::DestinationState as S;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// How long one read waits before the stop flag is looked at, and the
/// longest a tag may take to arrive once it has begun. Between tags `feed`
/// decides how long is too long (`Reader::ready`): five seconds once live,
/// thirty for a new connection's first frame. A one second wait here once
/// dropped and dialled again forever a stream whose keyframes were two
/// seconds apart.
const READ: Duration = Duration::from_secs(5);
/// The wait after a connection is lost, doubled each time one is lost
/// without going live, up to `LONGEST_RETRY`, and back to this once one did.
const FIRST_RETRY: Duration = Duration::from_secs(1);
const LONGEST_RETRY: Duration = Duration::from_secs(16);

pub struct Packager {
    pub stream: Arc<Stream>,
    pub live: Arc<super::live::Slot>,
    pub board: Arc<Board>,
    stop: Arc<AtomicBool>,
}

pub enum End {
    Stopped,
    Lost(String),
    /// What the output cannot carry, in a sentence.
    Refused(String),
    /// New caps: build again at once.
    Again,
}

impl Packager {
    /// Start one, with a thread for each of a ladder's further `rungs`.
    /// With no source yet it runs nothing, waits, and says why.
    pub fn start(stream: Arc<Stream>, source: Option<Source>, why_not: Option<String>, named: Vec<Sound>, rungs: Vec<Rung>, sound: impl Fn(bool, &str) -> String + Send + 'static) -> Packager {
        let (stop, board) = (Arc::new(AtomicBool::new(false)), Arc::new(Board::default()));
        let live = super::live::Slot::new(&stream.id);
        let Some(src) = source else {
            board.set(S::Waiting, why_not);
            return Packager { stream, live, board, stop };
        };
        let zero = Arc::new(Zero::default());
        let ids: Vec<String> = rungs.iter().map(|r| r.id.clone()).collect();
        let (st, b, s, z, l) = (stream.clone(), board.clone(), stop.clone(), zero.clone(), live.clone());
        let name = format!("gmx-hls-{}", stream.id);
        let ran = std::thread::Builder::new().name(name).spawn(move || {
            let shared = Shared { named: &named, rungs: &ids, zero: &z, live: &l };
            run(&src, &st, &b, &s, &shared, &sound)
        });
        if let Err(e) = ran {
            board.set(S::Failed, Some(format!("no thread for the packager ({e}); remove the output and add it again")));
        }
        for r in rungs {
            let (st, s, z) = (stream.clone(), stop.clone(), zero.clone());
            let name = format!("gmx-hls-{}-{}", stream.id, r.id);
            if let Err(e) = std::thread::Builder::new().name(name).spawn(move || super::rung::run(&r, &st, &z, &s)) {
                tracing::warn!(error = %e, "no thread for a ladder's rung; the master goes without it");
            }
        }
        Packager { stream, live, board, stop }
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for Packager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run(src: &Source, stream: &Arc<Stream>, board: &Board, stop: &AtomicBool, shared: &Shared, sound: &dyn Fn(bool, &str) -> String) {
    let (mut ever, mut retry) = (false, FIRST_RETRY);
    while !stop.load(Ordering::Relaxed) {
        if board.state() != S::Failed {
            board.set(if ever { S::Reconnecting } else { S::Connecting }, board.read().error);
        }
        let end = match flv::Reader::open(src.relay, &src.path, READ) {
            Ok(reader) => {
                if ever {
                    board.reconnected();
                }
                ever = true;
                session(reader, stream, board, stop, shared, sound)
            }
            Err(e) => End::Lost(format!("the relay at {} did not answer ({e})", src.relay)),
        };
        let wait = match end {
            End::Stopped => return,
            End::Again => continue,
            End::Lost(why) => {
                if board.state() == S::Live {
                    retry = FIRST_RETRY;
                }
                board.set(S::Reconnecting, Some(why));
                let wait = retry;
                retry = (retry * 2).min(LONGEST_RETRY);
                wait
            }
            End::Refused(why) => {
                board.set(S::Failed, Some(why));
                Duration::from_secs(5)
            }
        };
        let until = std::time::Instant::now() + wait;
        while !stop.load(Ordering::Relaxed) && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
