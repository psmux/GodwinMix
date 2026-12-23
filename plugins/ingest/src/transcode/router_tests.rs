use std::sync::Arc;

use super::*;
use crate::hub::Recv;

fn tag(kind: TagKind, ms: u32) -> MediaTag {
    MediaTag { track: 0, kind, timestamp_ms: ms, keyframe: kind == TagKind::Video, sequence_header: false, payload: Arc::from(&[0x17u8, 1, 0, 0, 0, 1][..]) }
}

/// The sound times that go out of a pair whose picture starts at `start`.
fn sound(start: u32, tags: &[(TagKind, u32)]) -> Vec<u32> {
    let hub = Hub::new();
    let router = Router::new(hub.clone(), "church");
    let copy = |what: &str| Some(format!("copy:main:{what}"));
    router.set_outputs(vec![Output { key: "pair".into(), video: copy("video"), audio: copy("audio"), tracks: Vec::new() }]);
    router.start();
    let reader = hub.subscribe("church", "pair");
    router.source("main", tag(TagKind::Video, start));
    let mut out = Vec::new();
    for (kind, ms) in tags {
        router.source("main", tag(*kind, *ms));
        while let Recv::Tag(t) = reader.recv_timeout(Duration::from_millis(20)) {
            if t.kind == TagKind::Audio {
                out.push(t.timestamp_ms);
            }
        }
    }
    out
}

#[test]
fn a_converted_streams_sound_goes_on_past_the_wrap_and_none_from_before_its_picture_goes_out() {
    use TagKind::{Audio as A, Video as V};
    let top = u32::MAX;
    assert_eq!(sound(top - 50, &[(A, top - 90), (A, top - 40), (V, top), (A, 5), (V, 39), (A, 45)]), [top - 40, 5, 45]);
}

#[test]
fn a_pair_up_for_longer_than_half_the_clock_keeps_its_sound() {
    use TagKind::{Audio as A, Video as V};
    let day = 86_400_000u32;
    let mut tags = Vec::new();
    for d in 1..60u32 {
        tags.extend([(V, day.wrapping_mul(d)), (A, day.wrapping_mul(d).wrapping_add(10))]);
    }
    assert_eq!(sound(0, &tags).len(), 59);
}
