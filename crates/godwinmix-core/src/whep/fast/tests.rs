use super::*;

fn video(key: bool, n: u8) -> Frame {
    Frame::new(VIDEO, key, u64::from(n) * 33_000, 0, &[0, 0, 0, 1, 0x67, 0x64, 0x00, 0x1f, n])
}

fn audio(n: u8) -> Frame {
    Frame::new(AUDIO, true, u64::from(n) * 10_000, 0, &[n])
}

fn drain(rx: &mut mpsc::Receiver<Arc<Frame>>) -> Vec<(u8, bool, u8)> {
    let mut out = Vec::new();
    while let Ok(f) = rx.try_recv() {
        out.push((f.kind, f.key, *f.wire.last().unwrap()));
    }
    out
}

#[test]
fn a_frame_goes_on_the_wire_with_its_kind_flags_and_both_clocks() {
    let f = Frame::new(VIDEO, true, 0x0102, 0x0304, &[9, 8]);
    assert_eq!(f.wire.len(), HEADER + 2);
    assert_eq!(&f.wire[..2], &[VIDEO, 1]);
    assert_eq!(u64::from_be_bytes(f.wire[2..10].try_into().unwrap()), 0x0102);
    assert_eq!(u64::from_be_bytes(f.wire[10..18].try_into().unwrap()), 0x0304);
    assert_eq!(&f.wire[18..], &[9, 8]);
}

#[test]
fn a_new_viewer_starts_on_the_newest_keyframe_with_everything_since() {
    let hub = Hub::new();
    hub.push(video(true, 1));
    hub.push(video(false, 2));
    hub.push(video(true, 3));
    hub.push(audio(4));
    hub.push(video(false, 5));
    let (_, mut rx) = hub.join();
    assert_eq!(drain(&mut rx), vec![(VIDEO, true, 3), (AUDIO, true, 4), (VIDEO, false, 5)]);
    hub.push(video(false, 6));
    assert_eq!(drain(&mut rx), vec![(VIDEO, false, 6)]);
    assert_eq!(hub.shape().video.as_deref(), Some("avc1.64001f"));
}

#[test]
fn a_viewer_joining_before_any_keyframe_waits_for_one() {
    let hub = Hub::new();
    hub.push(video(false, 1));
    let (_, mut rx) = hub.join();
    hub.push(audio(2));
    hub.push(video(false, 3));
    assert!(drain(&mut rx).is_empty());
    hub.push(video(true, 4));
    hub.push(audio(5));
    assert_eq!(drain(&mut rx), vec![(VIDEO, true, 4), (AUDIO, true, 5)]);
}

#[test]
fn a_viewer_joining_with_no_keyframe_kept_asks_the_encoder_for_one() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let hub = Hub::new();
    let asked = Arc::new(AtomicUsize::new(0));
    let a = asked.clone();
    hub.on_no_keyframe(move || {
        a.fetch_add(1, Ordering::SeqCst);
    });
    let _first = hub.join();
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    hub.push(video(true, 1));
    let _second = hub.join();
    assert_eq!(asked.load(Ordering::SeqCst), 1, "a kept keyframe needs no asking");
}

#[test]
fn a_viewer_that_asks_to_skip_gets_the_next_keyframe_and_nothing_before() {
    let hub = Hub::new();
    hub.push(video(true, 1));
    let (id, mut rx) = hub.join();
    drain(&mut rx);
    hub.skip(id);
    hub.push(video(false, 2));
    hub.push(audio(3));
    hub.push(video(true, 4));
    assert_eq!(drain(&mut rx), vec![(VIDEO, true, 4)]);
}

#[test]
fn a_stalled_viewer_is_dropped_to_a_keyframe_and_holds_nobody_up() {
    let hub = Hub::new();
    hub.push(video(true, 0));
    let (_, mut slow) = hub.join();
    let (_, mut quick) = hub.join();
    for n in 0..(QUEUE + 10) {
        hub.push(video(false, (n % 200) as u8));
        drain(&mut quick);
    }
    assert!(hub.skipped() >= 1, "the stalled viewer was marked to skip");
    hub.push(video(false, 201));
    assert_eq!(drain(&mut quick), vec![(VIDEO, false, 201)]);
    let backlog = drain(&mut slow).len();
    assert!(backlog <= QUEUE + 2, "the stalled viewer's queue stopped growing at {backlog}");
    hub.push(video(true, 202));
    assert_eq!(drain(&mut slow), vec![(VIDEO, true, 202)]);
}

#[test]
fn a_viewer_that_left_is_forgotten() {
    let hub = Hub::new();
    let (id, rx) = hub.join();
    let (_, rx2) = hub.join();
    assert_eq!(hub.viewers(), 2);
    hub.leave(id);
    drop(rx);
    drop(rx2);
    hub.push(video(true, 1));
    assert_eq!(hub.viewers(), 0);
}

#[test]
fn the_codec_string_comes_off_the_sps_whatever_comes_before_it() {
    let au = [0, 0, 0, 1, 0x09, 0xf0, 0, 0, 1, 0x67, 0x42, 0xc0, 0x1e, 0xaa, 0, 0, 1, 0x68, 0xce];
    assert_eq!(codec_of(&au).as_deref(), Some("avc1.42c01e"));
    assert_eq!(nals(&au).count(), 3);
    assert_eq!(codec_of(&[0, 0, 1, 0x65, 1, 2]), None);
}

#[test]
fn the_hello_names_the_codecs_once_known() {
    let hub = Hub::new();
    hub.set_audio(true);
    hub.set_size(1280, 720);
    assert!(hub.hello()["video"].is_null());
    hub.push(video(true, 1));
    let h = hub.hello();
    assert_eq!(h["video"]["codec"], "avc1.64001f");
    assert_eq!(h["video"]["width"], 1280);
    assert_eq!(h["audio"]["codec"], "opus");
    assert!(h["server_us"].as_u64().unwrap() > 1_600_000_000_000_000);
}
