//! How far apart a publisher's keyframes are, from their timestamps. A
//! viewer who joins by WebRTC, or an HLS segment, waits for the next one, so
//! the operator is shown it beside the ways a watch link offers.

/// Gaps kept: the longest of them is reported, which is what a viewer
/// joining at the wrong moment waits.
const KEPT: usize = 4;

#[derive(Default)]
pub struct KeyInterval {
    last: Option<u32>,
    gaps: [u32; KEPT],
    at: usize,
    told: u32,
}

impl KeyInterval {
    /// One video frame. True when the interval is first known, or has moved
    /// by more than a quarter since it was last told: worth an event.
    pub fn frame(&mut self, timestamp_ms: u32, key: bool) -> bool {
        if !key {
            return false;
        }
        if let Some(prev) = self.last.replace(timestamp_ms) {
            let gap = timestamp_ms.wrapping_sub(prev);
            if gap > 0 && gap < 60_000 {
                self.gaps[self.at % KEPT] = gap;
                self.at += 1;
            }
        }
        let ms = self.ms().unwrap_or(0);
        let moved = ms > 0 && (self.told == 0 || ms.abs_diff(self.told) > self.told / 4);
        if moved {
            self.told = ms;
        }
        moved
    }

    /// The longest of the last few gaps, once one is known.
    pub fn ms(&self) -> Option<u32> {
        self.gaps.iter().copied().max().filter(|m| *m > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gap_between_keyframes_is_told_once_and_again_when_it_moves() {
        let mut k = KeyInterval::default();
        assert!(!k.frame(0, true), "one keyframe is no interval yet");
        assert!(!k.frame(33, false));
        assert!(k.frame(2000, true));
        assert_eq!(k.ms(), Some(2000));
        assert!(!k.frame(4000, true), "the same interval is not news");
        for t in [5000, 6000, 7000, 8000] {
            k.frame(t, true);
        }
        assert_eq!(k.ms(), Some(1000), "the old two second gaps have left the window");
    }
}
