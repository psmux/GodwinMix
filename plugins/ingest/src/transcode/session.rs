//! One stream being converted: a reader of the hub, the pipeline built
//! while its publisher is live, and the pairs its destinations read.
//!
//! ```text
//!   hub reader ──► thread ──┬──► Input ──► appsrc ─ decode ─ scale ─ encode ─ appsink ─┐
//!                           └──► Router (the stream's own tags) ◄──────────────────────┘
//!                                   └──► renditions hub ──► restream senders
//! ```
//!
//! The reader is an ordinary hub reader with a bounded queue. The thread
//! never waits on a decoder: one that cannot keep up, or has stopped, loses
//! whole GOPs at its own input (`input.rs`), and the publisher never
//! notices. There is one reader and one decode however many destinations
//! the stream converts for.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::graph::Graph;
use super::input::Input;
use super::router::{Output, Router};
use super::sink::Route;
use super::spec::NodeSpec;
use crate::hub::{Hub, Recv};
use crate::media_tag::{TagKind, Unwrapped};

const LOOK: Duration = Duration::from_millis(250);

/// The shortest time between two rebuilds of a node that keeps failing.
const AGAIN: Duration = Duration::from_secs(5);

struct Shared {
    router: Arc<Router>,
    input: Input,
    graph: Mutex<Option<Graph>>,
    nodes: Mutex<Vec<NodeSpec>>,
    /// Nodes that would not run in this session or the last, and why.
    failed: Mutex<HashMap<String, String>>,
    /// When each failed node was last built again.
    restarted: Mutex<HashMap<String, Instant>>,
    /// Nodes that failed again too soon after their last build, to be built
    /// again once `AGAIN` has passed.
    owed: Mutex<HashSet<String>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Session {
    stop: Arc<AtomicBool>,
    shared: Arc<Shared>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Session {
    pub fn start(hub: Hub, renditions: Hub, app: &str, stream: &str, nodes: Vec<NodeSpec>, outputs: Vec<Output>) -> Session {
        let router = Arc::new(Router::new(renditions, app));
        router.set_nodes(&nodes.iter().map(|n| (n.id.clone(), n.raw.clone())).collect::<Vec<_>>());
        router.set_outputs(outputs);
        let shared = Arc::new(Shared { router, input: Input::default(), graph: Mutex::default(), nodes: Mutex::new(nodes), failed: Mutex::default(), restarted: Mutex::default(), owed: Mutex::default() });
        let stop = Arc::new(AtomicBool::new(false));
        let (me, halt, app, stream) = (shared.clone(), stop.clone(), app.to_string(), stream.to_string());
        let thread = std::thread::Builder::new().name(format!("gmx-transcode-{stream}")).spawn(move || run(&me, &halt, &hub, &app, &stream)).ok();
        Session { stop, shared, thread }
    }

    /// New nodes or new pairs, applied to the running pipeline at once.
    pub fn update(&self, nodes: Vec<NodeSpec>, outputs: Vec<Output>) {
        let s = &self.shared;
        s.router.set_nodes(&nodes.iter().map(|n| (n.id.clone(), n.raw.clone())).collect::<Vec<_>>());
        *lock(&s.nodes) = nodes.clone();
        if let Some(graph) = lock(&s.graph).as_mut() {
            let route: Arc<dyn Route> = s.router.clone();
            graph.apply(&nodes, &s.input, &route);
            lock(&s.failed).extend(graph.failed.clone());
        }
        s.router.set_outputs(outputs);
    }

    /// Hand the decoded pictures to `tap`, or stop.
    pub fn set_tap(&self, tap: Option<super::router::Tap>) {
        self.shared.router.set_tap(tap);
    }

    /// Why a node is not producing, if it is not.
    pub fn failed(&self, node: &str) -> Option<String> {
        lock(&self.shared.failed).get(node).cloned()
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    #[cfg(test)]
    pub fn pipeline(&self) -> Option<gstreamer::Pipeline> {
        lock(&self.shared.graph).as_ref().map(|g| g.pipeline().clone())
    }

    /// Whether its thread has taken its pipeline down and ended.
    pub fn ended(&self) -> bool {
        self.thread.as_ref().is_none_or(|t| t.is_finished())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run(s: &Shared, stop: &AtomicBool, hub: &Hub, app: &str, stream: &str) {
    if let Err(e) = gmx_netkit::init() {
        lock(&s.failed).insert("*".into(), e);
        return;
    }
    while !stop.load(Ordering::Relaxed) {
        // Every track: a rendition may convert each sound track.
        let reader = hub.subscribe_all(app, stream);
        let (mut base, mut clock) = (None, Unwrapped::default());
        let mut looked = Instant::now();
        loop {
            let tag = match reader.recv_timeout(LOOK) {
                Recv::Tag(t) => Some(t),
                Recv::Ended => break,
                Recv::Timeout => None,
            };
            if stop.load(Ordering::Relaxed) {
                break;
            }
            if looked.elapsed() >= Duration::from_secs(1) {
                looked = Instant::now();
                errors(s);
            }
            let Some(tag) = tag else { continue };
            if lock(&s.graph).is_none() {
                begin(s);
            }
            let header = tag.sequence_header || tag.kind == TagKind::Script;
            let at = clock.at(tag.timestamp_ms);
            if base.is_none() && !header {
                base = Some(at);
                s.router.set_base(tag.timestamp_ms);
                s.router.start();
            }
            s.input.push(&tag, at - base.unwrap_or(at));
            s.router.source(stream, tag);
        }
        // The publisher left, or the stream is no longer converted.
        s.router.stop();
        lock(&s.graph).take();
        s.input.reset();
    }
}

/// A session's pipeline, built from the nodes as they are now.
fn begin(s: &Shared) {
    let mut graph = Graph::new();
    let route: Arc<dyn Route> = s.router.clone();
    let nodes = lock(&s.nodes).clone();
    graph.apply(&nodes, &s.input, &route);
    *lock(&s.failed) = graph.failed.clone();
    lock(&s.owed).clear();
    *lock(&s.graph) = Some(graph);
}

/// Errors since the last look. A node that failed is built again with
/// everything reading it, at most once every `AGAIN`: an AAC encoder that
/// refused one odd frame of a broadcast stayed down for good before, and
/// its output went on without sound. One that fails again sooner is owed a
/// build once `AGAIN` has passed: its error has left the bus by then, and
/// an NVENC encoder that failed twice in a row at a headend's start was
/// never built again.
fn errors(s: &Shared) {
    let mut graph = lock(&s.graph);
    let Some(graph) = graph.as_mut() else { return };
    let mut owed = lock(&s.owed);
    for (node, why) in graph.errors() {
        eprintln!("transcode: {node}: {why}");
        lock(&s.failed).insert(node.clone(), why);
        owed.insert(node);
    }
    let mut tried = lock(&s.restarted);
    let again: Vec<String> = owed.iter().filter(|n| tried.get(*n).is_none_or(|t| t.elapsed() >= AGAIN)).cloned().collect();
    if again.is_empty() {
        return;
    }
    for node in &again {
        owed.remove(node);
        tried.insert(node.clone(), Instant::now());
    }
    drop((owed, tried));
    eprintln!("transcode: building {} again", again.join(", "));
    graph.take_down(again.clone(), &s.input);
    let route: Arc<dyn Route> = s.router.clone();
    graph.apply(&lock(&s.nodes), &s.input, &route);
    let mut failed = lock(&s.failed);
    failed.retain(|id, _| !again.contains(id) || graph.failed.contains_key(id));
}
