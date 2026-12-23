//! A stream that crosses the 32 bit wrap, through `flvdemux`. A mixer source
//! and an SRT player both read the hub through one.

use std::sync::{Arc, Mutex};

use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app::{AppSink, AppSinkCallbacks, AppSrc};

const AVCC: [u8; 15] = [1, 0x64, 0, 0x1f, 0xff, 0xe1, 0, 2, 0x67, 0xaa, 1, 0, 2, 0x68, 0xbb];

#[test]
fn flvdemux_goes_on_past_the_wrap_with_picture_and_sound_together() {
    gmx_netkit::init().unwrap();
    let line = "appsrc name=in is-live=true format=bytes caps=video/x-flv ! flvdemux name=d \
                d.video ! queue ! appsink name=v sync=false async=false d.audio ! queue ! appsink name=a sync=false async=false";
    let pipe = gst::parse::launch(line).unwrap().downcast::<gst::Pipeline>().unwrap();
    let times = |name: &str| {
        let got = Arc::new(Mutex::new(Vec::new()));
        let keep = got.clone();
        let sink: AppSink = pipe.by_name(name).unwrap().downcast().unwrap();
        let took = move |s: &AppSink| {
            let sample = s.pull_sample().map_err(|_| gst::FlowError::Eos)?;
            keep.lock().unwrap().push(sample.buffer().unwrap().dts_or_pts().unwrap().mseconds() as i64);
            Ok(gst::FlowSuccess::Ok)
        };
        sink.set_callbacks(AppSinkCallbacks::builder().new_sample(took).build());
        got
    };
    let (video, audio) = (times("v"), times("a"));
    gmx_netkit::flv_wrap::carry_on(&pipe.by_name("d").unwrap());
    let src: AppSrc = pipe.by_name("in").unwrap().downcast().unwrap();
    pipe.set_state(gst::State::Playing).unwrap();
    let push = |bytes: Vec<u8>| src.push_buffer(gst::Buffer::from_mut_slice(bytes)).unwrap();
    let start = u32::MAX - 1_999;
    push(super::header());
    push(super::video(start, &[&[0x17, 0, 0, 0, 0][..], &AVCC].concat()));
    push(super::audio(start, &[0xaf, 0, 0x11, 0x90]));
    for n in 0..100u32 {
        let ms = start.wrapping_add(n * 40);
        push(super::video(ms, &[if n % 25 == 0 { 0x17 } else { 0x27 }, 1, 0, 0, 0, 0, 0, 0, 2, 0x65, 1]));
        push(super::audio(ms, &[0xaf, 1, 0x21, 0x10, 4]));
    }
    src.end_of_stream().unwrap();
    let bus = pipe.bus().unwrap();
    let end = bus.timed_pop_filtered(gst::ClockTime::from_seconds(10), &[gst::MessageType::Eos, gst::MessageType::Error]);
    assert!(matches!(end.as_ref().map(|m| m.view()), Some(gst::MessageView::Eos(_))), "{end:?}");
    let (video, audio) = (video.lock().unwrap().clone(), audio.lock().unwrap().clone());
    pipe.set_state(gst::State::Null).unwrap();
    assert_eq!((video.len(), audio.len()), (100, 100));
    for (name, t) in [("picture", &video), ("sound", &audio)] {
        let steps: Vec<i64> = t.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(steps.iter().all(|s| (0..=80).contains(s)), "the {name}'s steps in ms: {steps:?}");
    }
    let apart = video.iter().zip(&audio).map(|(v, a)| (v - a).abs()).max().unwrap();
    assert!(apart <= 40, "picture and sound {apart} ms apart");
}
