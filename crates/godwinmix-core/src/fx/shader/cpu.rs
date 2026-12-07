//! Software versions of the shaders that ship with the mixer, for a machine
//! with no GStreamer GL: a Raspberry Pi with no GL in its runtime, a server
//! with no display, a laptop whose driver will not give GStreamer a context.
//!
//! Each is written to the same idea as its GLSL rather than to the same
//! arithmetic, and in integer rows and lookups where the GLSL has floats,
//! so it runs at 1080p30 on one core. The two look alike side by side; they
//! are not the same to the pixel and nothing relies on that.

use super::super::frame::Pic;
use crate::overlay::blend::Planes;
use std::sync::Arc;

#[path = "cpu_motion.rs"]
pub mod motion;

/// One frame of a transition: the old picture, the frame holding the new
/// one (written in place), and the progress.
pub type Shader = Arc<dyn Fn(&Pic<'_>, &mut Planes<'_>, f64) + Send + Sync>;

/// The software version of a shipped shader, by the name it ships under,
/// as it ships.
pub fn find(name: &str) -> Option<Shader> {
    find_in(name, "")
}

/// The software version of a shader, read with its own source: a copy of
/// `motion-blur` under a name that starts with it keeps its own angle and
/// strength.
pub fn find_in(name: &str, source: &str) -> Option<Shader> {
    match name {
        "glitch-slice" => Some(Arc::new(glitch_slice)),
        "ripple" => Some(Arc::new(ripple)),
        n if is_motion(n) => {
            let m = motion::Motion::from_source(source);
            Some(Arc::new(move |old: &Pic<'_>, f: &mut Planes<'_>, t: f64| motion::draw(m, old, f, t)))
        }
        _ => None,
    }
}

/// Whether a shader of this name has a software version.
pub fn has(name: &str) -> bool {
    matches!(name, "glitch-slice" | "ripple") || is_motion(name)
}

fn is_motion(name: &str) -> bool {
    name == "motion-blur" || name.starts_with("motion-blur-")
}

fn hash(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}

/// Bands of the picture jump sideways, and each band changes to the new
/// scene at its own moment. `glitch-slice.glsl`.
fn glitch_slice(old: &Pic<'_>, f: &mut Planes<'_>, t: f64) {
    const BANDS: f32 = 24.0;
    let (w, h) = (f.width as usize, f.height as usize);
    let p = t as f32;
    let step = (p * 12.0).floor();
    let mut line = vec![0u8; w];
    let band = |y: usize, rows: usize| ((y as f32 / rows as f32) * BANDS).floor();
    let shift = |row: f32| ((hash(row + step * 7.0) - 0.5) * 2.0 * 0.12 * (p * std::f32::consts::PI).sin()) as f64;
    let new_now = |row: f32| p >= hash(row * 3.1) * 0.8 + 0.1;
    for (plane, rows, cols) in [(0usize, h, w), (1, h / 2, w / 2), (2, h / 2, w / 2)] {
        for y in 0..rows {
            let row = band(y, rows);
            let by = ((shift(row) * cols as f64).round() as i64).rem_euclid(cols as i64) as usize;
            let (dst, ds) = match plane {
                0 => (&mut *f.y, f.strides[0]),
                1 => (&mut *f.u, f.strides[1]),
                _ => (&mut *f.v, f.strides[2]),
            };
            let src: &[u8] = if new_now(row) {
                line[..cols].copy_from_slice(&dst[y * ds..y * ds + cols]);
                &line[..cols]
            } else {
                let o = [old.y, old.u, old.v][plane];
                &o[y * old.strides[plane]..y * old.strides[plane] + cols]
            };
            let out = &mut dst[y * ds..y * ds + cols];
            out[..cols - by].copy_from_slice(&src[by..]);
            out[cols - by..].copy_from_slice(&src[..by]);
        }
    }
}

/// Rings run out from the centre and the new scene comes up through them.
/// `ripple.glsl`. The wave is smooth, so its offset is worked out once per
/// four by four block of luma and every pixel in the block moves the same.
fn ripple(old: &Pic<'_>, f: &mut Planes<'_>, t: f64) {
    let (w, h) = (f.width as usize, f.height as usize);
    let p = t as f32;
    let amp = 0.04 * (p * std::f32::consts::PI).sin();
    let up = {
        let x = ((p - 0.25) / 0.5).clamp(0.0, 1.0);
        (x * x * (3.0 - 2.0 * x) * 255.0) as u32
    };
    let (bw, bh) = (w.div_ceil(4), h.div_ceil(4));
    // Offsets in luma pixels, by block.
    let mut offset = vec![(0i32, 0i32); bw * bh];
    for by in 0..bh {
        let dy = (by as f32 * 4.0 + 2.0) / h as f32 - 0.5;
        for bx in 0..bw {
            let dx = (bx as f32 * 4.0 + 2.0) / w as f32 - 0.5;
            let dist = (dx * dx + dy * dy).sqrt().max(1e-4);
            let wave = (dist * 28.0 - p * 40.0).sin() * amp;
            offset[by * bw + bx] = ((dx / dist * wave * w as f32) as i32, (dy / dist * wave * h as f32) as i32);
        }
    }
    let new: [Vec<u8>; 3] = [f.y.to_vec(), f.u.to_vec(), f.v.to_vec()];
    for (plane, shift) in [(0usize, 0u32), (1, 1), (2, 1)] {
        let (rows, cols) = (h >> shift, w >> shift);
        let (dst, ds) = match plane {
            0 => (&mut *f.y, f.strides[0]),
            1 => (&mut *f.u, f.strides[1]),
            _ => (&mut *f.v, f.strides[2]),
        };
        let (o, os, n) = ([old.y, old.u, old.v][plane], old.strides[plane], &new[plane]);
        for y in 0..rows {
            let brow = ((y << shift) >> 2) * bw;
            let line = &mut dst[y * ds..y * ds + cols];
            for (x, out) in line.iter_mut().enumerate() {
                let (ox, oy) = offset[brow + ((x << shift) >> 2)];
                let sx = (x as i32 + (ox >> shift)).clamp(0, cols as i32 - 1) as usize;
                let sy = (y as i32 + (oy >> shift)).clamp(0, rows as i32 - 1) as usize;
                *out = match up {
                    0 => o[sy * os + sx],
                    255 => n[sy * ds + sx],
                    _ => ((o[sy * os + sx] as u32 * (255 - up) + n[sy * ds + sx] as u32 * up + 127) / 255) as u8,
                };
            }
        }
    }
}