//! The picture since a watch link's newest keyframe, kept while nobody
//! watches it by WebRTC or the fast mode, for the pipeline the first such
//! viewer builds. A station passes the encoder's stream through and cannot
//! ask it for a keyframe, so this is how that viewer gets a picture at once.
//!
//! The frames are the feed's own buffers, shared and not copied, so keeping
//! them costs a reference per frame and one keyframe group of memory.

use bytes::Bytes;

/// The most frames kept: ten seconds at 60 fps. A group longer than that is
/// dropped and the next keyframe starts a new one.
pub const FRAMES: usize = 600;

#[derive(Default)]
pub struct Gop {
    frames: Vec<(Bytes, usize, bool)>,
}

impl Gop {
    /// One video frame as the feed read it, `skip` bytes of FLV header on
    /// its front. A keyframe starts the group again.
    pub fn keep(&mut self, body: &Bytes, skip: usize, key: bool) {
        if key {
            self.frames.clear();
        } else if self.frames.is_empty() {
            return;
        }
        if self.frames.len() >= FRAMES {
            self.frames.clear();
            return;
        }
        self.frames.push((body.clone(), skip, key));
    }

    /// The group, keyframe first, as the pipeline takes frames, leaving it
    /// empty: a running pipeline keeps its own.
    pub fn take(&mut self) -> Vec<(Bytes, bool)> {
        std::mem::take(&mut self.frames).into_iter().filter(|(b, skip, _)| b.len() > *skip).map(|(b, skip, key)| (b.slice(skip..), key)).collect()
    }

    pub fn clear(&mut self) {
        self.frames.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(n: u8) -> Bytes {
        Bytes::from(vec![0x17, 1, 0, 0, 0, n])
    }

    #[test]
    fn the_group_starts_at_a_keyframe_and_is_handed_over_without_its_header() {
        let mut g = Gop::default();
        g.keep(&tag(1), 5, false);
        assert!(g.take().is_empty(), "nothing before the first keyframe");
        g.keep(&tag(2), 5, true);
        g.keep(&tag(3), 5, false);
        g.keep(&tag(4), 5, true);
        g.keep(&tag(5), 5, false);
        let got = g.take();
        assert_eq!(got, vec![(Bytes::from_static(&[4]), true), (Bytes::from_static(&[5]), false)]);
        assert!(g.take().is_empty(), "taking leaves it empty");
    }

    #[test]
    fn a_group_too_long_to_keep_waits_for_the_next_keyframe() {
        let mut g = Gop::default();
        g.keep(&tag(0), 5, true);
        for _ in 0..FRAMES {
            g.keep(&tag(1), 5, false);
        }
        assert!(g.take().is_empty());
    }
}
