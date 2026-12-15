//! A mosaic that changes shape under a client that is watching it.
//!
//! Every client asks for its own width and rate, and the mosaic runs at the
//! widest and fastest of them. A still asks for the configured size and goes
//! a while later, a page that is hidden lets its panel go, a panel that is
//! resized asks for another width. Each of those changed the wanted shape,
//! and each change took the running mosaic down before the new one was
//! built, so the operator watching at their own unchanged size saw the
//! preview, the programme and every thumbnail go black for the length of a
//! build. On a loaded laptop a build takes seconds, and a client polling
//! stills every few seconds kept the picture black or blinking for good.
//!
//! These drive a real mixer, its loop and its worker, and watch the mosaic
//! from the side of the client that never changed what it asked for.

use super::*;
use crate::multiview::{MultiviewHandle, MultiviewRequest, MultiviewSubscription};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

pub(super) fn two_sources() -> crate::config::Config {
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.multiview.enabled = true;
    cfg.multiview.width = 640;
    cfg.multiview.height = 360;
    cfg.multiview.fps = 8;
    cfg.multiview.linger_secs = 0;
    cfg.sources = vec![SourceConfig::bare("cam1", "test://smpte"), SourceConfig::bare("cam2", "test://ball")];
    cfg
}

/// The next frame, skipping a lag, or `None` after `within`.
pub(super) async fn frame_within(sub: &mut MultiviewSubscription, within: Duration) -> Option<Arc<[u8]>> {
    let deadline = tokio::time::Instant::now() + within;
    loop {
        match tokio::time::timeout_at(deadline, sub.recv()).await {
            Ok(Ok(frame)) => return Some(frame),
            Ok(Err(tokio::sync::broadcast::error::RecvError::Lagged(_))) => continue,
            _ => return None,
        }
    }
}

/// A frame `width` wide, or `None` after `within`.
pub(super) async fn frame_at(sub: &mut MultiviewSubscription, width: u32, within: Duration) -> Option<Arc<[u8]>> {
    let deadline = tokio::time::Instant::now() + within;
    while let Some(frame) = frame_within(sub, deadline.saturating_duration_since(tokio::time::Instant::now())).await {
        if crate::snapshot::decode_jpeg(&frame).is_ok_and(|img| img.width() == width) {
            return Some(frame);
        }
    }
    None
}

/// Counts every moment the mosaic was not there, sampled every 10 ms: the
/// times it went from built to not built, and the samples it spent down
/// after it was first built.
struct Watch {
    stop: Arc<AtomicBool>,
    downs: Arc<AtomicU32>,
    down_samples: Arc<AtomicU32>,
    task: tokio::task::JoinHandle<()>,
}

impl Watch {
    fn start(mv: MultiviewHandle) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let downs = Arc::new(AtomicU32::new(0));
        let down_samples = Arc::new(AtomicU32::new(0));
        let task = {
            let (stop, downs, down_samples) = (stop.clone(), downs.clone(), down_samples.clone());
            tokio::spawn(async move {
                let mut was = mv.is_built();
                let mut seen = was;
                while !stop.load(Ordering::Relaxed) {
                    let built = mv.is_built();
                    if !built && seen {
                        down_samples.fetch_add(1, Ordering::Relaxed);
                        if was {
                            downs.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    seen |= built;
                    was = built;
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
        };
        Self { stop, downs, down_samples, task }
    }

    async fn finish(self) -> (u32, u32) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.task.await;
        (self.downs.load(Ordering::Relaxed), self.down_samples.load(Ordering::Relaxed))
    }
}

/// The operator's page watches at 640 wide and 25 frames a second, and a
/// client asking for source stills wider than their cells holds the mosaic
/// at 960 for a moment and lets it go, over and over (`snapshot::wide` does
/// exactly that). The operator must never lose the picture, and their frames
/// must keep coming.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_client_coming_and_going_at_another_width_never_blanks_the_mosaic() {
    gst::init().unwrap();
    let (mut mix, handle, commands, _bus) = Mixer::build(two_sources()).unwrap();
    mix.start().unwrap();
    let mv = mix.multiview_handle();
    let thread = spawn(mix, commands, handle.clone());
    let slack = crate::plugin::harness::timing_slack();

    let mut operator = mv.subscribe(MultiviewRequest { fps: 25, width: 640 });
    let first = frame_within(&mut operator, Duration::from_secs(10).mul_f64(slack)).await;
    assert!(first.is_some(), "the operator never saw a first frame");

    let watch = Watch::start(mv.clone());
    let mut longest = Duration::ZERO;
    let mut frames = 0u32;
    let churn = Instant::now();
    let mut last = Instant::now();
    for _ in 0..8 {
        // A wide still: held a moment, then let go.
        let still = mv.subscribe(MultiviewRequest { fps: 0, width: 960 });
        let held = Instant::now();
        while held.elapsed() < Duration::from_millis(350) {
            if frame_within(&mut operator, Duration::from_millis(100)).await.is_some() {
                longest = longest.max(last.elapsed());
                last = Instant::now();
                frames += 1;
            }
        }
        drop(still);
        let gone = Instant::now();
        while gone.elapsed() < Duration::from_millis(350) {
            if frame_within(&mut operator, Duration::from_millis(100)).await.is_some() {
                longest = longest.max(last.elapsed());
                last = Instant::now();
                frames += 1;
            }
        }
    }
    let churned = churn.elapsed();
    let (downs, down_samples) = watch.finish().await;

    // The width follows the widest client, in place: a still at 960 makes
    // 960 wide frames, and when it goes the operator's 640 come back.
    let still = mv.subscribe(MultiviewRequest { fps: 0, width: 960 });
    let wide = frame_at(&mut operator, 960, Duration::from_secs(4).mul_f64(slack)).await;
    drop(still);
    let narrow = frame_at(&mut operator, 640, Duration::from_secs(4).mul_f64(slack)).await;

    drop(operator);
    handle.send(Command::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || thread.join()).await.unwrap().unwrap();

    println!(
        "{frames} frames in {churned:?}, longest gap {longest:?}, mosaic down {downs} times for {} ms",
        down_samples * 10
    );
    assert_eq!(downs, 0, "the mosaic went down {downs} times under a client whose ask never changed");
    assert!(
        longest < Duration::from_millis(800).mul_f64(slack),
        "the operator waited {longest:?} for a frame while another client came and went"
    );
    assert!(wide.is_some(), "a client asking for 960 never got a 960 wide frame");
    assert!(narrow.is_some(), "the mosaic never came back to the operator's 640");
}

/// A faster client that comes and goes: a page asking 25 frames a second that
/// is hidden and shown again, beside a client at the configured 8. The rate
/// goes up once and stays up while the faster client keeps coming back, so
/// the mosaic is rebuilt once, not twice per visit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_faster_client_coming_and_going_rebuilds_the_mosaic_once() {
    gst::init().unwrap();
    let (mut mix, handle, commands, _bus) = Mixer::build(two_sources()).unwrap();
    mix.start().unwrap();
    let mv = mix.multiview_handle();
    let thread = spawn(mix, commands, handle.clone());
    let slack = crate::plugin::harness::timing_slack();

    let mut steady = mv.subscribe(MultiviewRequest::configured());
    assert!(
        frame_within(&mut steady, Duration::from_secs(10).mul_f64(slack)).await.is_some(),
        "no first frame"
    );
    let watch = Watch::start(mv.clone());
    for _ in 0..5 {
        let fast = mv.subscribe(MultiviewRequest { fps: 25, width: 0 });
        // Long enough for a rebuild to finish, so each visit is a real one.
        assert!(
            frame_within(&mut steady, Duration::from_secs(10).mul_f64(slack)).await.is_some(),
            "no frame while the faster client was here"
        );
        tokio::time::sleep(Duration::from_millis(600)).await;
        drop(fast);
        tokio::time::sleep(Duration::from_millis(600)).await;
    }
    // Still running at the faster rate, inside the hold.
    let shape = mv.shape();
    let (downs, _) = watch.finish().await;

    drop(steady);
    handle.send(Command::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || thread.join()).await.unwrap().unwrap();

    println!("mosaic down {downs} times over five visits, at {shape:?} after");
    assert!(downs <= 1, "the mosaic went down {downs} times for one faster client coming and going");
    assert_eq!(shape.map(|s| s.fps), Some(25), "the rate fell straight back when the faster client left");
}

/// A build that comes back after a client has come at another width is kept
/// and given the new width. It used to be thrown away and built again, and a
/// client that kept changing what it asked for faster than a build took kept
/// every client's picture black. The loop is driven by hand here, so the
/// second client arrives exactly while the build is out.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_build_overtaken_by_another_width_is_kept() {
    gst::init().unwrap();
    let (mut mix, _handle, mut commands, _bus) = Mixer::build(two_sources()).unwrap();
    mix.start().unwrap();
    let mv = mix.multiview_handle();

    let _operator = mv.subscribe(MultiviewRequest { fps: 8, width: 640 });
    let asked = mv.wanted().expect("a subscriber wants a mosaic");
    mix.multiview_demand(crate::multiview::DemandAt { demand: Demand::Build(asked), generation: mv.generation() })
        .unwrap();
    assert!(mix.mosaic_out(), "the build did not go to a worker");
    let back = loop {
        match tokio::time::timeout(Duration::from_secs(20), commands.recv()).await {
            Ok(Some(Command::MosaicBuilt(back))) => break *back,
            Ok(Some(_)) => continue,
            _ => panic!("the worker never came back"),
        }
    };
    // Somebody else arrives at another width while the build is out.
    let _wider = mv.subscribe(MultiviewRequest { fps: 8, width: 960 });
    mix.mosaic_built(back).unwrap();

    let here = mix.multiview.as_ref().map(|m| m.shape());
    let out = mix.mosaic_out();
    mix.shutdown();
    assert!(!out, "the build was thrown away and another sent out");
    assert_eq!(
        here.map(|s| (s.width, s.fps)),
        Some((960, 8)),
        "the build was not kept, or not given the width asked for meanwhile"
    );
}
