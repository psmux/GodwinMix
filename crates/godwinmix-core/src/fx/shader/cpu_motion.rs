//! The software version of `motion-blur.glsl`, and of every copy of it
//! whose name starts with `motion-blur`: the two defaults, `angle` and
//! `strength`, are read from the copy's own source.
//!
//! The GLSL takes sixteen samples along the direction. Here the smear is a
//! box along the nearer axis worked with a running sum, one add a pixel
//! whatever its length, and the other part of the direction only moves the
//! picture. A diagonal copy smears straight across rather than on the slant;
//! side by side the two read the same.

use crate::fx::frame::Pic;
use crate::overlay::blend::Planes;

/// The two parameters, as the shader file sets them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    /// Degrees: 0 right, 90 up, 180 left, 270 down.
    pub angle: f32,
    /// 0 to 1.
    pub strength: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Motion { angle: 0.0, strength: 0.6 }
    }
}

impl Motion {
    /// Read `angle` and `strength` from a shader's uniform defaults, keeping
    /// the shipped value for either that is missing.
    pub fn from_source(source: &str) -> Motion {
        let mut m = Motion::default();
        if let Some(v) = uniform(source, "angle") {
            m.angle = v;
        }
        if let Some(v) = uniform(source, "strength") {
            m.strength = v.clamp(0.0, 1.0);
        }
        m
    }
}

/// The default of `uniform float name; // = value`.
fn uniform(source: &str, name: &str) -> Option<f32> {
    source.lines().find_map(|line| {
        let (decl, comment) = line.trim().strip_prefix("uniform ")?.split_once("//")?;
        let decl = decl.trim().trim_end_matches(';');
        (decl.split_whitespace().nth(1)? == name).then_some(())?;
        comment.trim().strip_prefix('=')?.trim().trim_end_matches(';').trim().parse().ok()
    })
}

/// One plane's geometry and how this frame moves it.
struct Plane {
    cols: usize,
    rows: usize,
    /// How far the old picture has moved, in this plane's pixels, x right
    /// and y down.
    shift: (i64, i64),
    /// Half the smear's length in pixels.
    half: i64,
    horizontal: bool,
    /// How much of the old picture is left, 0 to 256.
    keep: u32,
}

/// One frame: old smeared and moved over the new one already in `f`.
pub fn draw(m: Motion, old: &Pic<'_>, f: &mut Planes<'_>, t: f64) {
    let p = t as f32;
    let (dx, dy) = (m.angle.to_radians().cos(), -m.angle.to_radians().sin());
    let travel = p * p * 1.4;
    let smear = m.strength * 0.35 * (p * std::f32::consts::PI).sin();
    let fade = 1.0 - smoothstep(0.9, 1.0, p);
    let horizontal = dx.abs() >= dy.abs();
    let (w, h) = (f.width as usize, f.height as usize);
    for (i, shift) in [(0usize, 0u32), (1, 1), (2, 1)] {
        let (cols, rows) = (w >> shift, h >> shift);
        let major = if horizontal { dx.abs() * cols as f32 } else { dy.abs() * rows as f32 };
        let plane = Plane {
            cols,
            rows,
            shift: ((dx * travel * cols as f32).round() as i64, (dy * travel * rows as f32).round() as i64),
            half: (smear * major / 2.0).round() as i64,
            horizontal,
            keep: (fade * 256.0) as u32,
        };
        let (dst, ds) = match i {
            0 => (&mut *f.y, f.strides[0]),
            1 => (&mut *f.u, f.strides[1]),
            _ => (&mut *f.v, f.strides[2]),
        };
        smear_plane(&plane, [old.y, old.u, old.v][i], old.strides[i], dst, ds);
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Each line along the smear's axis: a running sum of the old line it now
/// shows, and every pixel the box around where it came from.
fn smear_plane(p: &Plane, old: &[u8], os: usize, new: &mut [u8], ns: usize) {
    let (lines, n, across, along) = if p.horizontal { (p.rows, p.cols, p.shift.1, p.shift.0) } else { (p.cols, p.rows, p.shift.0, p.shift.1) };
    let at = |line: usize, i: usize, stride: usize| if p.horizontal { line * stride + i } else { i * stride + line };
    let window = (2 * p.half + 1) as u32;
    let mut sum = vec![0u32; n + 1];
    for line in 0..lines {
        let from = line as i64 - across;
        if from < 0 || from >= lines as i64 {
            continue;
        }
        for i in 0..n {
            sum[i + 1] = sum[i] + old[at(from as usize, i, os)] as u32;
        }
        for i in 0..n {
            let c = i as i64 - along;
            let (lo, hi) = ((c - p.half).max(0), (c + p.half).min(n as i64 - 1));
            if lo > hi {
                continue;
            }
            let count = (hi - lo + 1) as u32;
            let o = (sum[hi as usize + 1] - sum[lo as usize]) / count;
            let cover = count * p.keep / window;
            let d = &mut new[at(line, i, ns)];
            *d = ((*d as u32 * (256 - cover) + o * cover + 128) >> 8) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_read_from_a_copy_of_the_shader() {
        let src = "uniform float angle; // = 90.0\nuniform float strength; // = 2.0\nvec4 transition(vec2 uv) { return vec4(0.0); }";
        assert_eq!(Motion::from_source(src), Motion { angle: 90.0, strength: 1.0 });
        assert_eq!(Motion::from_source("vec4 transition(vec2 uv);"), Motion::default());
        let shipped = include_str!("../../../../../graphics/starters/motion-blur/motion-blur.glsl");
        assert_eq!(Motion::from_source(shipped), Motion::default());
    }
}
