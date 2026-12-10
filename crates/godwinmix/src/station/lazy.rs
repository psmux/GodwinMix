//! `[runtime] lazy_media`: the shows, which hold every media pipeline, the
//! encoders, the preview renderers and the encoder calibration, run only
//! while something needs them.
//!
//! The station starts with no show and no calibration. It keeps the control
//! port, the channels and the ingest listener, which is all a mixer nobody is
//! using needs. A show starts when a channel stream goes live, when a studio
//! client opens its connection, or when anything asks a show for something.
//! Once no stream has been live and no client connected for
//! `lazy_media_linger_seconds`, the shows are stopped again. A show a person
//! stopped from the shows panel stays stopped: only shows that lazy media
//! itself put to sleep are woken.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tracing::info;

use super::state::Station;
use super::supervise;

/// How often the station looks whether the shows can sleep.
const SWEEP: Duration = Duration::from_secs(2);
/// How long after the first wake the encoder calibration may start, when this
/// machine has none stored yet.
const CALIBRATE_AFTER: Duration = Duration::from_secs(30);

pub struct Lazy {
    station: Weak<Station>,
    linger: Duration,
    /// Shows lazy media put to sleep, or never started, and wakes again.
    asleep: Mutex<BTreeSet<String>>,
    /// Open studio connections.
    clients: AtomicUsize,
    /// The last moment anything needed the shows.
    busy_at: Mutex<Instant>,
    /// Whether the encoder calibration has been let run.
    calibrating: AtomicBool,
}

/// A studio connection, counted while it is open.
pub struct Client(Arc<Lazy>);

impl Drop for Client {
    fn drop(&mut self) {
        self.0.clients.fetch_sub(1, Ordering::SeqCst);
        self.0.touch();
    }
}

impl Lazy {
    /// Take over starting `shows`: none starts until something needs it.
    pub fn start(st: &Arc<Station>, shows: Vec<String>, linger: Duration) -> Arc<Lazy> {
        let lazy = Arc::new(Lazy {
            station: Arc::downgrade(st),
            linger,
            asleep: Mutex::new(shows.into_iter().collect()),
            clients: AtomicUsize::new(0),
            busy_at: Mutex::new(Instant::now()),
            calibrating: AtomicBool::new(false),
        });
        let sweeper = Arc::downgrade(&lazy);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(SWEEP).await;
                let Some(lazy) = sweeper.upgrade() else { return };
                lazy.sweep().await;
            }
        });
        info!(linger_secs = linger.as_secs(), "lazy media: no show runs until a stream or a studio client needs one");
        lazy
    }

    /// Something needs the shows now.
    pub fn touch(&self) {
        *self.busy_at.lock() = Instant::now();
    }

    /// A studio connection opened: wake the shows and count it until it
    /// closes.
    pub fn client(self: &Arc<Self>) -> Client {
        self.clients.fetch_add(1, Ordering::SeqCst);
        self.wake();
        Client(self.clone())
    }

    /// Whether `id` is asleep because of lazy media.
    pub fn sleeps(&self, id: &str) -> bool {
        self.asleep.lock().contains(id)
    }

    /// Start every show lazy media put to sleep. Answers whether any was.
    pub fn wake(&self) -> bool {
        self.touch();
        let ids: Vec<String> = std::mem::take(&mut *self.asleep.lock()).into_iter().collect();
        if ids.is_empty() {
            return false;
        }
        let Some(st) = self.station.upgrade() else { return false };
        if !self.calibrating.swap(true, Ordering::SeqCst) {
            // Not beside the show's own start: the calibration loads every
            // core for a while, and the first picture would wait for it.
            let later = Arc::downgrade(&st);
            tokio::spawn(async move {
                tokio::time::sleep(CALIBRATE_AFTER).await;
                let Some(st) = later.upgrade() else { return };
                let Some(lazy) = st.lazy.get() else { return };
                // Asleep again by now: the next wake tries again.
                if lazy.asleep.lock().is_empty() {
                    st.render.begin();
                } else {
                    lazy.calibrating.store(false, Ordering::SeqCst);
                }
            });
        }
        for id in &ids {
            supervise::start(&st, id);
        }
        info!(shows = ?ids, "lazy media: woke the shows");
        true
    }

    /// A studio connection is open, a channel stream is live, or a show has
    /// something going out (a stream or a recording nobody is watching).
    fn needed(&self, st: &Station) -> bool {
        self.clients.load(Ordering::SeqCst) > 0
            || st.channels.get().is_some_and(|c| c.receiving())
            || !st.on_air.lock().is_empty()
    }

    async fn sweep(&self) {
        let Some(st) = self.station.upgrade() else { return };
        if self.needed(&st) {
            return self.touch();
        }
        if self.busy_at.lock().elapsed() < self.linger {
            return;
        }
        // One lock at a time: `addr_of` takes the procs and then the registry.
        let ids: Vec<String> =
            st.registry.lock().records.iter().filter(|r| !r.stopped && r.compositing).map(|r| r.id.clone()).collect();
        let supervised: Vec<String> = {
            let procs = st.procs.lock();
            ids.into_iter().filter(|id| procs.get(id).is_some_and(|p| p.stop.is_some())).collect()
        };
        let running: Vec<String> = {
            let asleep = self.asleep.lock();
            supervised.into_iter().filter(|id| !asleep.contains(id)).collect()
        };
        if running.is_empty() {
            return;
        }
        info!(shows = ?running, idle_secs = self.busy_at.lock().elapsed().as_secs(), "lazy media: nothing needs the shows; stopping them");
        for id in &running {
            supervise::stop(&st, id).await;
            // Something may have needed it while it stopped.
            self.asleep.lock().insert(id.clone());
        }
        if self.needed(&st) {
            self.wake();
        }
    }
}
