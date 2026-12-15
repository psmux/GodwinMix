//! A keyed presenter between a background and a desk, on a running
//! programme, read back off the programme frames.
//!
//! The presenter is `test://smpte` keyed on its green bar: the green bar
//! must show the background through it, the white bar must stay white, and a
//! transparent PNG above the presenter in the stack must cover it.

use godwinmix_core::config::{Config, Params, SourceConfig};
use godwinmix_core::mixer::slots::{ItemFilter, Placement, Sizing};
use godwinmix_core::mixer::{self, Command, Mixer, MixerHandle, ProgramScene};
use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[path = "overlay/support.rs"]
mod support;
use support::*;

const BLUE: (u8, u8, u8) = (32, 240, 118);
const RED: (u8, u8, u8) = (63, 102, 240);

/// Where the bars of `test://smpte` are on the 320 wide canvas, in the top
/// two thirds: each is a seventh of the width.
const WHITE_BAR: usize = 20;
const GREEN_BAR: usize = 160;
const RED_BAR: usize = 250;

fn keyed(id: &str, params: &str) -> Placement {
    let params: Params = toml::from_str(params).unwrap();
    Placement {
        filters: vec![ItemFilter { type_id: "chroma/filter".into(), name: None, params }],
        ..full(id)
    }
}

fn is_white(p: (u8, u8, u8)) -> bool {
    p.0 > 160 && (p.1 as i32 - 128).abs() < 10 && (p.2 as i32 - 128).abs() < 10
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_key_shows_the_background_through_the_screen_and_the_desk_stays_in_front() {
    let dir = scratch("virtual-set");
    let desk = dir.join("desk.png");
    half_red_png(&desk, 64, 36);
    let (handle, frames, thread) = running();
    add(&handle, SourceConfig::bare("set", "test://blue")).await;
    add(&handle, SourceConfig::bare("presenter", "test://smpte")).await;
    add(&handle, SourceConfig::bare("desk", &desk.to_string_lossy())).await;
    let presenter = keyed("presenter", "color = \"#00c000\"");
    take(&handle, vec![full("set"), presenter, at("desk", 0, 100, 100, 40)]).await;
    settle(1_500).await;
    let f = frames.latest().expect("programme frames");
    let (screen, white, in_front) = (f.yuv(GREEN_BAR, 40), f.yuv(WHITE_BAR, 60), f.yuv(WHITE_BAR, 110));
    stop(handle, thread);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(near(screen, BLUE), "the green bar shows the set behind it, not black: {screen:?}");
    assert!(is_white(white), "the white bar is still the presenter: {white:?}");
    assert!(near(in_front, RED), "the desk is drawn in front of the presenter: {in_front:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_to_the_key_applies_on_air_with_no_rebuild_and_no_gap() {
    let (handle, frames, thread, pipeline) = running_with_pipeline();
    add(&handle, SourceConfig::bare("set", "test://blue")).await;
    add(&handle, SourceConfig::bare("presenter", "test://smpte")).await;
    take(&handle, vec![full("set"), keyed("presenter", "color = \"#00c000\"")]).await;
    settle(1_200).await;
    let before = frames.latest().unwrap().yuv(RED_BAR, 60);
    let bin = key_bins(&pipeline);
    frames.intervals.lock().unwrap().clear();
    // A second on air with the key in place first: a pad fed nothing at all
    // would stall the programme here, which is why the key sends gaps.
    settle(1_000).await;
    // The garbage matte pulled in from the right: the red bar is outside it.
    take(&handle, vec![full("set"), keyed("presenter", "color = \"#00c000\"\nmatte_right = 0.4")]).await;
    settle(800).await;
    let f = frames.latest().unwrap();
    let (after, white) = (f.yuv(RED_BAR, 60), f.yuv(WHITE_BAR, 60));
    let worst = frames.worst_interval();
    let bin_after = key_bins(&pipeline);
    stop(handle, thread);
    assert!(!near(before, BLUE), "before, the red bar is the presenter: {before:?}");
    assert!(near(after, BLUE), "after, the matte keys it away: {after:?}");
    assert!(is_white(white), "inside the matte nothing changed: {white:?}");
    assert_eq!(bin.len(), 1, "one key in the programme: {bin:?}");
    assert_eq!(bin, bin_after, "the same key bin, changed in place rather than built again");
    let slack = godwinmix_core::plugin::harness::timing_slack();
    assert!(worst < 34.0 * 2.0 * slack, "no gap on the programme: worst interval {worst:.1} ms");
}

/// The names of the key bins in the programme. Each build takes a new name,
/// so the same name before and after means the same bin.
fn key_bins(pipeline: &gst::Pipeline) -> Vec<String> {
    pipeline
        .iterate_recurse()
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| e.name().to_string())
        .filter(|n| n.starts_with("filter-chroma-") && !n.ends_with("-key"))
        .collect()
}

/// What a person does from the composer: the scene is on air unkeyed, the
/// key goes on, and later comes off. The programme never stops, nothing is
/// rebuilt but the item's own chain, and the compositor stays in I420 the
/// whole time: the board draws the key, so no format changes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_key_added_and_taken_off_on_air_keeps_the_programme_running() {
    let (handle, frames, thread, pipeline) = running_with_pipeline();
    add(&handle, SourceConfig::bare("set", "test://blue")).await;
    add(&handle, SourceConfig::bare("presenter", "test://smpte")).await;
    take(&handle, vec![full("set"), full("presenter")]).await;
    settle(1_200).await;
    let format = || programme_format(&pipeline);
    let (plain, plain_format) = (frames.latest().unwrap().yuv(GREEN_BAR, 40), format());
    let mark = frames.mark();
    take(&handle, vec![full("set"), keyed("presenter", "color = \"#00c000\"")]).await;
    settle(1_000).await;
    let f = frames.latest().unwrap();
    let (keyed_screen, keyed_white, keyed_format) = (f.yuv(GREEN_BAR, 40), f.yuv(WHITE_BAR, 60), format());
    take(&handle, vec![full("set"), full("presenter")]).await;
    settle(1_000).await;
    let after = frames.latest().unwrap().yuv(GREEN_BAR, 40);
    let (worst, _) = frames.worst_since(mark);
    let count = frames.mark() - mark;
    stop(handle, thread);
    assert!(!near(plain, BLUE), "unkeyed, the green bar is the presenter: {plain:?}");
    assert!(near(keyed_screen, BLUE), "keyed, the green bar shows the set: {keyed_screen:?}");
    assert!(is_white(keyed_white), "keyed, the white bar is still the presenter: {keyed_white:?}");
    assert!(!near(after, BLUE), "with the key off, the presenter is whole again: {after:?}");
    assert_eq!(plain_format.as_deref(), Some("I420"), "the programme is composited in I420");
    assert_eq!(keyed_format, plain_format, "a key does not change the compositor's format");
    assert!(count >= 45, "about 60 frames in two seconds, got {count}");
    let slack = godwinmix_core::plugin::harness::timing_slack();
    assert!(worst < 34.0 * 2.0 * slack, "the key going on and off left a gap of {worst:.1} ms");
}

/// The format on the compositor's output, as negotiated.
fn programme_format(pipeline: &gst::Pipeline) -> Option<String> {
    let caps = pipeline.by_name("vmix-caps")?.static_pad("src")?.current_caps()?;
    caps.structure(0)?.get::<String>("format").ok()
}


/// The caps each compositor pad holds, by the event that brought them.
fn caps_events(pipeline: &gst::Pipeline) -> Vec<(String, gst::Seqnum)> {
    let vmix = pipeline.by_name("vmix").expect("the programme compositor");
    vmix.sink_pads()
        .into_iter()
        .filter_map(|p| Some((p.name().to_string(), p.sticky_event::<gst::event::Caps>(0)?.seqnum())))
        .collect()
}

/// A key going on or off relinks above the presenter's compositor pad, and
/// the new link sends the same caps again. The compositor takes any caps
/// event as a format change: it throws away the frame it was making and
/// waits for a new buffer on every pad, which put a programme frame 70 to
/// 90 ms late on a slow machine. The pad keeps the caps event it had.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_key_going_on_or_off_does_not_send_the_compositor_its_caps_again() {
    let (handle, _frames, thread, pipeline) = running_with_pipeline();
    add(&handle, SourceConfig::bare("set", "test://blue")).await;
    add(&handle, SourceConfig::bare("presenter", "test://smpte")).await;
    take(&handle, vec![full("set"), full("presenter")]).await;
    settle(800).await;
    let before = caps_events(&pipeline);
    take(&handle, vec![full("set"), keyed("presenter", "color = \"#00c000\"")]).await;
    settle(500).await;
    let keyed_on = caps_events(&pipeline);
    take(&handle, vec![full("set"), full("presenter")]).await;
    settle(500).await;
    let keyed_off = caps_events(&pipeline);
    let bins = key_bins(&pipeline);
    stop(handle, thread);
    assert!(before.len() >= 2, "the set and the presenter both have caps: {before:?}");
    assert!(bins.is_empty(), "the key came off again: {bins:?}");
    assert_eq!(keyed_on, before, "the key going on sent a compositor pad its caps again");
    assert_eq!(keyed_off, before, "the key coming off sent a compositor pad its caps again");
}
