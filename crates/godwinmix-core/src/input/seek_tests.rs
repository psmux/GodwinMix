use super::*;
use crate::gstutil::make;
use std::time::Duration;

/// A clip with no sound, as the normaliser builds one: the picture into its
/// sink, and an audio chain into a sink of its own with nothing upstream.
fn video_only() -> (gst::Pipeline, gst::Element) {
    let _ = gst::init();
    let pipeline = gst::Pipeline::new();
    let src = make("videotestsrc", "clip").unwrap();
    src.set_property("num-buffers", 300i32);
    let video = make("fakesink", "clip-vproxy").unwrap();
    let aconv = make("audioconvert", "clip-aconv").unwrap();
    let audio = make("fakesink", "clip-aproxy").unwrap();
    // Nothing will ever reach it, so it must not wait to preroll.
    audio.set_property("async", false);
    pipeline.add_many([&src, &video, &aconv, &audio]).unwrap();
    src.link(&video).unwrap();
    aconv.link(&audio).unwrap();
    pipeline.set_state(gst::State::Paused).unwrap();
    let (done, _, _) = pipeline.state(gst::ClockTime::from_seconds(5));
    done.expect("the clip prerolled");
    (pipeline, video)
}

const FLAGS: gst::SeekFlags = gst::SeekFlags::FLUSH.union(gst::SeekFlags::ACCURATE);

/// The cause: the sink with nothing behind it refuses, so the pipeline does.
#[test]
fn a_pipeline_with_a_soundless_audio_chain_refuses_a_seek() {
    let (pipeline, _) = video_only();
    let refused = pipeline.seek_simple(FLAGS, gst::ClockTime::from_seconds(2)).is_err();
    let _ = pipeline.set_state(gst::State::Null);
    assert!(refused, "the pipeline took the seek; the fallback is not needed");
}

/// The fix: the same seek lands through the picture's sink.
#[test]
fn a_video_only_clip_seeks_through_its_picture() {
    let (pipeline, video) = video_only();
    clip(&pipeline, &video, FLAGS, gst::ClockTime::from_seconds(2)).expect("the seek");
    let _ = pipeline.state(gst::ClockTime::from_seconds(5));
    std::thread::sleep(Duration::from_millis(100));
    let at = pipeline.query_position::<gst::ClockTime>();
    let _ = pipeline.set_state(gst::State::Null);
    assert!(at.is_some_and(|t| t >= gst::ClockTime::from_mseconds(1900)), "landed at {at:?}");
}

/// A four second H.264 MP4 with B-frames, as x264 and most cameras write one,
/// or `None` where this GStreamer cannot write one.
fn b_frame_clip(name: &str) -> Option<std::path::PathBuf> {
    let _ = gst::init();
    let dir = std::env::temp_dir().join(format!("gmx-seek-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("clip.mp4");
    let desc = format!(
        "videotestsrc num-buffers=120 pattern=ball ! video/x-raw,width=640,height=360,framerate=30/1 ! \
         x264enc speed-preset=veryfast key-int-max=60 bframes=2 ! video/x-h264,profile=high ! h264parse ! \
         mp4mux ! filesink location=\"{}\"",
        path.display().to_string().replace('\\', "/")
    );
    let pipeline = gst::parse::launch(&desc).ok()?;
    pipeline.set_state(gst::State::Playing).ok()?;
    let done = pipeline.bus()?.timed_pop_filtered(
        gst::ClockTime::from_seconds(30),
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    let _ = pipeline.set_state(gst::State::Null);
    done.filter(|m| m.type_() == gst::MessageType::Eos).map(|_| path)
}

/// Play `path` through `decoder` to its end `passes` times, seeking back to
/// the start after each end the way a clip set to repeat does, and answer the
/// pictures out of the decoder in each pass.
fn frames_per_pass(path: &std::path::Path, decoder: &str, passes: usize) -> Vec<u64> {
    let desc = format!(
        "filesrc location=\"{}\" ! qtdemux ! h264parse ! {decoder} ! fakesink name=pic",
        path.display().to_string().replace('\\', "/")
    );
    let pipeline = gst::parse::launch(&desc).unwrap().downcast::<gst::Pipeline>().unwrap();
    let sink = pipeline.by_name("pic").unwrap();
    let frames = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let f = frames.clone();
    sink.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |_, _| {
        f.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        gst::PadProbeReturn::Ok
    });
    pipeline.set_state(gst::State::Playing).unwrap();
    let bus = pipeline.bus().unwrap();
    let mut each = Vec::new();
    for _ in 0..passes {
        let end = bus.timed_pop_filtered(gst::ClockTime::from_seconds(20), &[gst::MessageType::Eos, gst::MessageType::Error]);
        assert!(end.is_some_and(|m| m.type_() == gst::MessageType::Eos), "a pass did not reach its end");
        each.push(frames.swap(0, std::sync::atomic::Ordering::Relaxed));
        clip(&pipeline, &sink, FLAGS | gst::SeekFlags::KEY_UNIT, gst::ClockTime::ZERO).expect("the seek back to the start");
    }
    let _ = pipeline.set_state(gst::State::Null);
    each
}

/// The 0.3.38 report: a clip set to repeat stood on its third frame for every
/// other pass. `openh264dec` keeps the end of stream it drained at EOS
/// through the flush of the seek back, and gives two or three pictures of
/// the next pass. The seek now restarts a decoder like that first.
#[test]
fn every_pass_of_a_clip_with_b_frames_decodes_after_a_seek_back_from_its_end() {
    let _ = gst::init();
    if gst::ElementFactory::find("openh264dec").is_none() {
        println!("skipping: openh264dec is not installed");
        return;
    }
    let Some(path) = b_frame_clip("repeat") else {
        println!("skipping: could not write an H.264 clip with x264enc and mp4mux");
        return;
    };
    let each = frames_per_pass(&path, "openh264dec", 4);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    assert!(each[0] >= 110, "the first pass decoded {} of 120 frames: {each:?}", each[0]);
    assert!(each.iter().all(|n| *n == each[0]), "a pass after a seek back decoded fewer frames: {each:?}");
}

/// A decoder in mid stream is left alone: only one that has drained is
/// restarted, so a scrub costs nothing more than it did.
#[test]
fn a_decoder_in_mid_stream_is_not_restarted_for_a_seek() {
    let _ = gst::init();
    if gst::ElementFactory::find("openh264dec").is_none() {
        println!("skipping: openh264dec is not installed");
        return;
    }
    let Some(path) = b_frame_clip("scrub") else {
        println!("skipping: could not write an H.264 clip with x264enc and mp4mux");
        return;
    };
    let desc = format!(
        "filesrc location=\"{}\" ! qtdemux ! h264parse ! openh264dec ! fakesink sync=true",
        path.display().to_string().replace('\\', "/")
    );
    let pipeline = gst::parse::launch(&desc).unwrap().downcast::<gst::Pipeline>().unwrap();
    pipeline.set_state(gst::State::Playing).unwrap();
    let _ = pipeline.state(gst::ClockTime::from_seconds(5));
    std::thread::sleep(Duration::from_millis(500));
    let mid = restart_drained_decoders(&pipeline);
    let end = pipeline.bus().unwrap().timed_pop_filtered(gst::ClockTime::from_seconds(20), &[gst::MessageType::Eos]);
    let after = restart_drained_decoders(&pipeline);
    let _ = pipeline.set_state(gst::State::Null);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    assert_eq!(mid, 0, "a decoder in mid stream was restarted");
    assert!(end.is_some(), "the clip did not reach its end");
    assert_eq!(after, 1, "the drained decoder was not restarted");
}
