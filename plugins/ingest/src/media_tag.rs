//! One FLV tag as it came off the wire, shared by every reader of a stream.

use std::sync::Arc;

/// What a tag carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagKind {
    Audio,
    Video,
    /// `onMetaData` and the other script data a publisher sends.
    Script,
}

/// One tag. Cloning it clones a pointer, never the payload.
#[derive(Debug, Clone)]
pub struct MediaTag {
    /// Which stream of its kind. 0 is the one every reader has always had;
    /// a headend input numbers its further sound tracks 1, 2, 3 in PMT
    /// order, and only a reader that asks for them is given them.
    pub track: u8,
    pub kind: TagKind,
    /// Milliseconds on the publisher's own timeline.
    pub timestamp_ms: u32,
    /// A video tag that starts a GOP. A reader that fell behind waits for one.
    pub keyframe: bool,
    /// The AVC or AAC sequence header, which a reader joining late must be
    /// given before any other tag of its kind.
    pub sequence_header: bool,
    pub payload: Arc<[u8]>,
}

/// A tag's time carried past the 32 bit wrap, which comes after 49.7 days: each time is read
/// as the one nearest the time before it, so a stream that never stops never goes back.
#[derive(Debug, Default, Clone, Copy)]
pub struct Unwrapped(Option<i64>);

impl Unwrapped {
    pub fn at(&mut self, ms: u32) -> i64 {
        let at = self.0.map_or(i64::from(ms), |last| last + ahead(ms, last as u32));
        self.0 = Some(at);
        at
    }
}

/// How far `ms` is ahead of `than` on a 32 bit clock that wraps; negative when it is behind.
pub fn ahead(ms: u32, than: u32) -> i64 {
    i64::from(ms.wrapping_sub(than) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_goes_on_past_the_wrap_and_small_steps_back_stay_small() {
        let mut t = Unwrapped::default();
        assert_eq!(t.at(u32::MAX - 9), 4_294_967_286);
        assert_eq!(t.at(30), 4_294_967_326);
        assert_eq!(t.at(u32::MAX), 4_294_967_295, "sound a little behind the picture");
        assert_eq!(t.at(70), 4_294_967_366);
        assert_eq!((ahead(5, u32::MAX), ahead(u32::MAX, 5)), (6, -6));
    }
}
