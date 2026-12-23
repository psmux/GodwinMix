use std::sync::Mutex;

use super::*;

struct Fixed(Mutex<std::vec::IntoIter<MediaTag>>);

impl Tags for Fixed {
    fn pop(&self, _: Duration) -> Pop {
        self.0.lock().unwrap().next().map_or(Pop::Closed, Pop::Tag)
    }
    fn skip_to_latest_keyframe(&self) {}
}

struct Times(Arc<Mutex<Vec<u32>>>);

impl Link for Times {
    fn send(&mut self, _: &MediaTag, timestamp_ms: u32) -> Result<usize, Failure> {
        self.0.lock().unwrap().push(timestamp_ms);
        Ok(1)
    }
    fn poll(&mut self) -> Result<(), Failure> {
        Ok(())
    }
    fn close(&mut self) {}
}

/// What a link opened at the first of `times` is sent.
fn sent(times: &[u32]) -> Vec<u32> {
    let tags: Vec<_> = times
        .iter()
        .map(|ms| MediaTag { track: 0, kind: TagKind::Video, timestamp_ms: *ms, keyframe: true, sequence_header: false, payload: Arc::from(&[0x17u8, 1, 0, 0, 0][..]) })
        .collect();
    let got = Arc::new(Mutex::new(Vec::new()));
    let mut sender = Sender {
        target: Target::new("out", "custom", "rtmp://192.0.2.1/live/x"),
        queue: Arc::new(Fixed(Mutex::new(tags.into_iter()))),
        board: Arc::new(Board::new()),
        stop: Arc::default(),
        pre: Preamble::default(),
    };
    assert!(matches!(sender.pump(Box::new(Times(got.clone())), None), End::Closed));
    let got = got.lock().unwrap().clone();
    got
}

#[test]
fn a_link_open_when_the_streams_clock_wraps_goes_on_from_where_it_was() {
    let top = u32::MAX;
    assert_eq!(sent(&[top - 99, top - 119, top - 9, 30, top - 2, 70]), [0, 0, 90, 130, 97, 170]);
}

#[test]
fn a_link_up_for_49_days_wraps_as_rtmp_does_and_goes_on() {
    let day = 86_400_000u32;
    let times: Vec<u32> = (0..60).map(|d| day.wrapping_mul(d).wrapping_add(5_000)).collect();
    let want: Vec<u32> = (0..60).map(|d| day.wrapping_mul(d)).collect();
    assert_eq!(sent(&times), want);
}
