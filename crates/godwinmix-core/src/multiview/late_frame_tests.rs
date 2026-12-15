//! A frame that leaves the appsink after the mosaic was taken down.
//!
//! The pipeline stops on a thread of its own, so the last frame or two can
//! reach `publish` after `mark_built(None)`. On a Windows runner on
//! 2026-12-15 one did, and `gmx_multiview_fps` read 1.8 with no mosaic
//! built: the clock started again at that frame and the rate decayed from
//! there, for as long as nobody asked for the mosaic again.

use super::*;

#[tokio::test]
async fn a_frame_after_the_teardown_leaves_the_fps_at_zero() {
    let sink = Arc::new(|_: DemandAt| {}) as DemandSink;
    let h = MultiviewHandle::new(MultiviewConfig::default(), tokio::runtime::Handle::current(), sink);
    let publisher = h.publisher();
    h.mark_built(Some(MultiviewShape { fps: 5, width: 320, height: 180 }));
    publisher.publish(Arc::from(&[0xFFu8, 0xD8][..]));
    std::thread::sleep(Duration::from_millis(20));
    assert!(h.fps() > 0.0, "a built mosaic with a frame out has a rate");

    h.mark_built(None);
    publisher.publish(Arc::from(&[0xFFu8, 0xD8][..]));
    std::thread::sleep(Duration::from_millis(20));
    let stats = h.stats();
    assert_eq!((stats.built, stats.fps, stats.frames), (false, 0.0, 0), "a late frame revived the mosaic's metrics");
}
