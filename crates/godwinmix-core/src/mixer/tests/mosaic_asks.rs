//! What the mosaic is built at, and that it is built at all.
//!
//! A client that asks for "whatever is configured" sends zeros, and the
//! mosaic runs at the highest width and rate anybody asks for. The zeros
//! used to be counted as zeros, so a client asking for the configured size
//! beside one asking for a smaller one got the smaller one, and never won.
//!
//! A build can fail on a busy machine (a source's thumbnail end refused, an
//! element that would not start). A failed build was not tried again until
//! some client came or went, so a page that stayed open watched nothing.
//!
//! Like `mosaic_resize`, these drive a real mixer, its loop and its worker,
//! and watch from the side of the client.

use super::mosaic_resize::{frame_at, frame_within, two_sources};
use super::*;
use crate::multiview::MultiviewRequest;

/// A still poller asking for small frames is subscribed first, then the
/// operator's page asks for the configured 640. The page must get 640.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_client_asking_for_the_configured_size_wins_over_a_smaller_one() {
    gst::init().unwrap();
    let (mut mix, handle, commands, _bus) = Mixer::build(two_sources()).unwrap();
    mix.start().unwrap();
    let mv = mix.multiview_handle();
    let thread = spawn(mix, commands, handle.clone());
    let slack = crate::plugin::harness::timing_slack();

    let mut small = mv.subscribe(MultiviewRequest { fps: 8, width: 320 });
    let first = frame_at(&mut small, 320, Duration::from_secs(10).mul_f64(slack)).await;
    let mut page = mv.subscribe(MultiviewRequest::configured());
    let configured = frame_at(&mut page, 640, Duration::from_secs(6).mul_f64(slack)).await;
    let shape = mv.shape();

    drop((small, page));
    handle.send(Command::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || thread.join()).await.unwrap().unwrap();

    assert!(first.is_some(), "the small client never got a 320 wide frame on its own");
    assert!(
        configured.is_some(),
        "the client asking for the configured 640 never got a 640 wide frame; the mosaic is at {shape:?}"
    );
}

/// The first two builds fail. The page that asked stays open and asks for
/// nothing more, and must still get a picture once a later build works.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_mosaic_build_is_tried_again_for_the_clients_already_there() {
    gst::init().unwrap();
    let (mut mix, handle, commands, _bus) = Mixer::build(two_sources()).unwrap();
    mix.start().unwrap();
    mix.mosaic.fail_builds = 2;
    let mv = mix.multiview_handle();
    let thread = spawn(mix, commands, handle.clone());
    let slack = crate::plugin::harness::timing_slack();

    let mut page = mv.subscribe(MultiviewRequest::configured());
    let started = Instant::now();
    let first = frame_within(&mut page, Duration::from_secs(15).mul_f64(slack)).await;
    let waited = started.elapsed();
    let built = mv.is_built();

    drop(page);
    handle.send(Command::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || thread.join()).await.unwrap().unwrap();

    println!("first frame after {waited:?} and two failed builds");
    assert!(first.is_some(), "two failed builds and the page that asked never saw a frame (built {built})");
}
