//! A Studio preview rebuilt while a clip plays draws the clip at once.
//!
//! The report: with a clip on air, the Studio preview stood on one frame for
//! about two seconds and then jumped about four whenever the preview
//! compositor was rebuilt, as a page does when it opens or resizes. The
//! programme beside it played smoothly. A clip decoded as far ahead of the
//! clock as the programme's queues let it, about five seconds, so the
//! preview's new branch off the clip's tile only got frames due five seconds
//! later, and had nothing to draw until then (`catch_up::pace`).

use super::seek_timing::{by_name, pump, write_h264};
use super::*;
use crate::multiview::{MultiviewRequest, PreviewRequest};
use parking_lot::Mutex as PMutex;
use std::sync::atomic::AtomicI64;

/// When each frame of the clip reached the rebuilt preview's compositor.
fn arrivals(comp: &gst::Element) -> Option<Arc<PMutex<Vec<Instant>>>> {
    let pad = comp
        .sink_pads()
        .into_iter()
        .filter_map(|p| p.peer())
        .find(|p| p.parent_element().is_some_and(|e| e.name().starts_with("pv-flip-clip")))?;
    let out = Arc::new(PMutex::new(Vec::new()));
    let o = out.clone();
    pad.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        o.lock().push(Instant::now());
        gst::PadProbeReturn::Ok
    });
    Some(out)
}

/// The most any frame of the clip was ahead of its time as it entered its
/// mosaic tile's queue, on the programme's clock.
fn tile_lead(tee: &gst::Element) -> Arc<AtomicI64> {
    let most = Arc::new(AtomicI64::new(i64::MIN));
    let m = most.clone();
    let el = tee.clone();
    tee.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |pad, info| {
        let Some(gst::PadProbeData::Buffer(b)) = &info.data else { return gst::PadProbeReturn::Ok };
        let (Some(clock), Some(base), Some(pts)) = (el.clock(), el.base_time(), b.pts()) else {
            return gst::PadProbeReturn::Ok;
        };
        let seg = pad.sticky_event::<gst::event::Segment>(0);
        if let Some(rt) = seg.and_then(|s| s.segment().downcast_ref::<gst::ClockTime>().and_then(|s| s.to_running_time(pts))) {
            let now = clock.time().nseconds() as i64 - base.nseconds() as i64;
            m.fetch_max(rt.nseconds() as i64 - now, Ordering::Relaxed);
        }
        gst::PadProbeReturn::Ok
    });
    most
}

#[tokio::test(flavor = "multi_thread")]
async fn a_preview_rebuilt_while_a_clip_plays_draws_it_at_once() {
    let _ = gst::init();
    let Some(path) = write_h264("ahead", 20) else {
        println!("skipping: could not write an H.264 clip (x264enc, mp4mux)");
        return;
    };
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.multiview.enabled = true;
    cfg.multiview.width = 320;
    cfg.multiview.height = 180;
    cfg.multiview.fps = 25;
    cfg.multiview.linger_secs = 0;
    let (mut mix, _handle, mut cmds, mut bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    let uri = crate::input::file_uri(&path);
    let src: SourceConfig = toml::from_str(&format!("id = \"clip\"\nuri = \"{uri}\"\n")).unwrap();
    mix.add_source(&src, None).expect("the clip is added");
    let id: SourceId = "clip".into();
    mix.take(Some(id.clone()), None).unwrap();
    let start = Instant::now();
    let mut tick = Instant::now();
    // Long enough for the clip to fill every queue it is allowed to.
    while start.elapsed() < Duration::from_millis(1500) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
    }
    let mv = mix.multiview_handle();
    let _mosaic = mv.subscribe(MultiviewRequest { fps: 25, width: 320 });
    let first = mv.subscribe_preview(PreviewRequest { fps: 25, width: 320, full: false });
    let cell = crate::multiview::preview::Cell {
        source: id.clone(), x: 0, y: 0, width: 320, height: 180, alpha: 1.0, rotation: 0.0,
        crop: (0.0, 0.0, 0.0, 0.0), sizing: Default::default(), filters: vec![],
    };
    let (mut celled, mut second, mut lead) = (false, None, None);
    let mut rebuilt: Option<(gst::Element, Instant)> = None;
    let mut drawn = None;
    while start.elapsed() < Duration::from_secs(9) {
        pump(&mut mix, &mut cmds, &mut bus, &mut tick).await;
        if !celled && mv.preview_built().is_some() {
            celled = true;
            mix.set_preview_cells(vec![cell.clone()]);
        }
        let pipeline = mix.multiview.as_ref().map(|m| m.pipeline().clone());
        if lead.is_none() {
            lead = pipeline.as_ref().and_then(|p| by_name(p, "mv-q-clip")).map(|t| tile_lead(&t));
        }
        // The rebuild: the page asks for the preview at another size.
        if second.is_none() && start.elapsed() > Duration::from_millis(2500) {
            second = Some(mv.subscribe_preview(PreviewRequest { fps: 25, width: 352, full: false }));
        }
        let Some(comp) = pipeline.as_ref().and_then(|p| by_name(p, "pv-comp")) else { continue };
        if second.is_some() && rebuilt.as_ref().is_none_or(|(c, _)| *c != comp) {
            rebuilt = Some((comp.clone(), Instant::now()));
            drawn = None;
        }
        if drawn.is_none() {
            if let Some((comp, _)) = &rebuilt {
                drawn = arrivals(comp);
            }
        }
    }
    drop((first, second));
    mix.shutdown();
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    let (_, built) = rebuilt.expect("the preview was never rebuilt");
    let drawn = drawn.expect("the rebuilt preview never drew the clip").lock().clone();
    let lead = lead.expect("the clip never had a mosaic tile").load(Ordering::Relaxed);
    assert!(!drawn.is_empty(), "the rebuilt preview got no frame of the clip");
    let wait = drawn[0].duration_since(built).as_millis();
    let gap = drawn.windows(2).map(|w| w[1].duration_since(w[0]).as_millis()).max().unwrap_or(0);
    eprintln!("rebuilt preview: first frame {wait} ms after it was built, longest gap {gap} ms; tile lead at most {} ms", lead / 1_000_000);
    assert!(lead < 1_000_000_000, "the clip's frames reached its tile {} ms ahead of their time", lead / 1_000_000);
    assert!(wait < 600, "the rebuilt preview waited {wait} ms for its first frame of the clip");
    assert!(gap < 400, "the rebuilt preview stood {gap} ms between two frames of the clip");
}
