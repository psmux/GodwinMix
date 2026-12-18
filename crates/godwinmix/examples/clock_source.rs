//! A source with the time painted into every frame, for measuring glass to
//! glass delay: what the watch page's `?bench=1` reads back.
//!
//! Each frame carries, across its top, 48 square cells in two rows of 24:
//! 44 bits of milliseconds since 1970 (most significant first) and a 4 bit
//! check (the 11 nibbles of that number added, mod 16), light for 1. The
//! time is taken the moment the frame is handed to the encoder, so the
//! delay measured covers encoding, publishing, the server and the player.
//!
//! ```sh
//! cargo run --release -p godwinmix --example clock_source -- \
//!     'rtmp://127.0.0.1:1935/sunday/main?psk=...' [--keyint 30] [--size 1280x720] [--fps 30]
//! ```
//!
//! H.264 from x264 (zerolatency, no B frames) and AAC, in FLV over RTMP, as
//! OBS would send them.

use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app as gst_app;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CELLS: usize = 24;
const BITS: u32 = 44;

fn arg(args: &[String], name: &str, default: &str) -> String {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| default.to_string())
}

/// The 48 bits painted for `ms`: the time, then its check.
fn bits(ms: u64) -> [bool; 48] {
    let ms = ms % (1 << BITS);
    let check = (0..11).map(|i| (ms >> (4 * i)) & 0xf).sum::<u64>() % 16;
    let word = (ms << 4) | check;
    std::array::from_fn(|i| (word >> (47 - i)) & 1 == 1)
}

/// Paint one I420 frame: a grey field, a bar that moves, and the cells.
fn paint(buf: &mut [u8], w: usize, h: usize, n: u64, ms: u64) {
    let (luma, chroma) = buf.split_at_mut(w * h);
    luma.fill(60);
    chroma.fill(128);
    let bar = (n as usize * 8) % w;
    for y in h / 3..h {
        for x in bar..(bar + 24).min(w) {
            luma[y * w + x] = 200;
        }
    }
    let cell = w / CELLS;
    for (i, on) in bits(ms).iter().enumerate() {
        let (cx, cy) = ((i % CELLS) * cell, (i / CELLS) * cell);
        let v = if *on { 235 } else { 16 };
        for y in cy..cy + cell {
            luma[y * w + cx..y * w + cx + cell].fill(v);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let url = args.first().filter(|a| !a.starts_with("--")).cloned().expect("give the RTMP address to publish to");
    let size = arg(&args, "--size", "1280x720");
    let (w, h) = size.split_once('x').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap())).expect("--size WxH");
    let fps: u64 = arg(&args, "--fps", "30").parse().expect("--fps N");
    let keyint = arg(&args, "--keyint", &fps.to_string());
    let bitrate = arg(&args, "--kbps", "2500");
    gst::init().expect("GStreamer");
    let line = format!(
        "appsrc name=src is-live=true format=time do-timestamp=true \
           caps=video/x-raw,format=I420,width={w},height={h},framerate={fps}/1 \
         ! x264enc tune=zerolatency speed-preset=ultrafast key-int-max={keyint} bitrate={bitrate} bframes=0 \
         ! video/x-h264,profile=baseline ! h264parse ! queue max-size-time=100000000 ! flvmux streamable=true latency=0 name=m \
         ! rtmp2sink location=\"{url}\" \
         audiotestsrc is-live=true wave=ticks ! audioconvert ! audioresample ! audio/x-raw,rate=48000,channels=2 \
         ! avenc_aac ! aacparse ! queue max-size-time=100000000 ! m."
    );
    let pipeline = gst::parse::launch(&line).expect("x264enc, avenc_aac, flvmux and rtmp2sink").downcast::<gst::Pipeline>().unwrap();
    let src = pipeline.by_name("src").unwrap().downcast::<gst_app::AppSrc>().unwrap();
    pipeline.set_state(gst::State::Playing).expect("playing");
    let every = Duration::from_micros(1_000_000 / fps);
    let start = Instant::now();
    let size = w * h * 3 / 2;
    eprintln!("publishing {w}x{h} at {fps} fps, a keyframe every {keyint} frames, to the address given");
    for n in 0u64.. {
        let due = start + every * n as u32;
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        let mut buffer = gst::Buffer::with_size(size).unwrap();
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
        paint(buffer.get_mut().unwrap().map_writable().unwrap().as_mut_slice(), w, h, n, ms);
        if src.push_buffer(buffer).is_err() {
            break;
        }
        if let Some(m) = pipeline.bus().unwrap().pop_filtered(&[gst::MessageType::Error]) {
            if let gst::MessageView::Error(e) = m.view() {
                eprintln!("the source stopped: {} ({:?})", e.error(), e.debug());
            }
            break;
        }
    }
    let _ = pipeline.set_state(gst::State::Null);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cells_carry_the_time_and_a_check_the_page_can_verify() {
        let ms = 1_766_000_123_456u64;
        let b = bits(ms);
        let back = b[..44].iter().fold(0u64, |acc, on| acc * 2 + u64::from(*on));
        assert_eq!(back, ms % (1 << 44));
        let check = b[44..].iter().fold(0u64, |acc, on| acc * 2 + u64::from(*on));
        assert_eq!(check, (0..11).map(|i| (back >> (4 * i)) & 0xf).sum::<u64>() % 16);
    }
}
