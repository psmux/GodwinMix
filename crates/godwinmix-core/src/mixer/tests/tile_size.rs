//! Tiles that follow the monitors.
//!
//! Every source's thumbnail end, the programme return and the pictures the
//! armed scene is composited from were made at 480 by 270 whatever the page
//! showed them at, so a Preview pane on a large screen was a small picture
//! scaled up. These drive a real mixer: a narrow watcher keeps the small
//! tiles, a wide one makes the mosaic again with wide tiles everywhere, and
//! the widest picture is the cap.

use super::*;
use crate::multiview::PreviewRequest;

fn caps_width(el: &gst::Element) -> i32 {
    let caps = el.property::<gst::Caps>("caps");
    caps.structure(0).and_then(|s| s.get::<i32>("width").ok()).expect("a width on the caps")
}

fn thumb_width(mix: &Mixer, id: &str) -> i32 {
    let slot = mix.sources.iter().find(|s| s.input.id == id).expect("the source");
    let filter = slot.input.pipeline.by_name(&format!("{id}-tcaps")).expect("a thumbnail end");
    caps_width(&filter)
}

fn return_width(mix: &Mixer) -> i32 {
    let filter = mix.return_chain.iter().find(|el| el.name() == "pgm-v-caps").expect("the return caps");
    caps_width(filter)
}

fn build_wanted(mix: &mut Mixer) -> crate::multiview::MultiviewShape {
    let shape = mix.mv.wanted().expect("a watcher wants a mosaic");
    mix.multiview_demand_inline(DemandAt { demand: Demand::Build(shape), generation: mix.mv.generation() })
        .expect("building the mosaic");
    shape
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wide_preview_makes_wide_tiles_and_a_narrow_one_does_not() {
    let mut mix = with_sources_and_mosaic(&["cam1"]).await;
    let narrow = mix.mv.subscribe_preview(PreviewRequest { fps: 8, width: 320, full: false });
    let shape = build_wanted(&mut mix);
    assert_eq!(shape.tile, crate::input::THUMB_WIDTH, "a small preview keeps the thumbnails");
    assert_eq!(thumb_width(&mix, "cam1"), crate::input::THUMB_WIDTH);
    assert_eq!(return_width(&mix), crate::input::THUMB_WIDTH);

    let wide = mix.mv.subscribe_preview(PreviewRequest { fps: 8, width: 1600, full: false });
    let shape = build_wanted(&mut mix);
    assert_eq!(shape.tile, crate::multiview::MAX_PICTURE_WIDTH, "a 1600 pixel preview wants 1080p tiles");
    assert_eq!(mix.multiview.as_ref().expect("a mosaic").shape().tile, shape.tile);
    assert_eq!(thumb_width(&mix, "cam1"), shape.tile, "the thumbnail end is made at the tile size");
    assert_eq!(return_width(&mix), shape.tile, "and so is the programme return");
    assert_eq!(mix.mv.preview_built().map(|p| p.width), Some(1600));
    drop(wide);
    drop(narrow);
    mix.shutdown();
}
