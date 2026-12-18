// Glass to glass measurement, loaded only with ?bench=1. The clock source
// (crates/godwinmix/examples/clock_source.rs) paints the time it made each
// frame across the top of the picture: 48 square cells in two rows of 24,
// 44 bits of milliseconds since 1970 and a 4 bit check, light for 1. This
// reads the cells off every frame the page shows and records how long ago,
// on the server's clock, that frame was made.
//
// The answer is on window.gmxBench: samples (ms), and summary() with the
// median and 95th percentile, and first(), the time to first picture, for
// dev/latency/run.mjs to collect.

import { median, quantile } from "./clock.js";

export const CELLS = 24;
export const BITS = 44;

/** The milliseconds a strip of cell brightnesses says, or null. */
export function decodeCells(light) {
  if (light.length < 2 * CELLS) return null;
  const bits = light.map((v) => (v > 128 ? 1 : 0));
  let ms = 0;
  for (let i = 0; i < BITS; i++) ms = ms * 2 + bits[i];
  let check = 0;
  for (let i = BITS; i < 48; i++) check = check * 2 + bits[i];
  return sumNibbles(ms) === check ? ms : null;
}

/** The check the source writes: the 11 nibbles of the time added, mod 16. */
export function sumNibbles(ms) {
  let s = 0;
  let v = ms;
  for (let i = 0; i < 11; i++) {
    s += v % 16;
    v = Math.floor(v / 16);
  }
  return s % 16;
}

/** The brightness at the middle of each cell of a frame `w` wide. */
export function readCells(g, w) {
  const cell = Math.floor(w / CELLS);
  const img = g.getImageData(0, 0, cell * CELLS, cell * 2).data;
  const light = [];
  for (let row = 0; row < 2; row++) {
    for (let c = 0; c < CELLS; c++) {
      const x = c * cell + (cell >> 1);
      const y = row * cell + (cell >> 1);
      light.push(img[(y * cell * CELLS + x) * 4]);
    }
  }
  return light;
}

export function startBench(video, offset) {
  const samples = [];
  const state = { way: "", samples, drawn: null };
  const now = () => Date.now() + offset();
  const record = (g, w) => {
    const made = decodeCells(readCells(g, w));
    if (made === null) return;
    const ago = (now() % 2 ** BITS) - made;
    if (ago > -50 && ago < 60000) samples.push({ way: state.way, ms: ago, at: Date.now() });
  };
  state.drawn = (canvas, g) => record(g, canvas.width);
  const scratch = document.createElement("canvas");
  const sg = scratch.getContext("2d", { willReadFrequently: true });
  const onFrame = (_, meta) => {
    if (!video.hidden && video.videoWidth) {
      scratch.width = video.videoWidth;
      scratch.height = Math.ceil(video.videoWidth / CELLS) * 2;
      sg.drawImage(video, 0, 0);
      const shownAt = performance.timeOrigin + meta.expectedDisplayTime;
      const made = decodeCells(readCells(sg, scratch.width));
      if (made !== null) {
        const ago = ((shownAt + offset()) % 2 ** BITS) - made;
        if (ago > -50 && ago < 60000) samples.push({ way: state.way, ms: ago, at: Date.now() });
      }
    }
    video.requestVideoFrameCallback(onFrame);
  };
  if (video.requestVideoFrameCallback) video.requestVideoFrameCallback(onFrame);
  state.summary = (way, since = 0) => {
    const ms = samples.filter((s) => (!way || s.way === way) && s.at >= since).map((s) => s.ms);
    return { way, count: ms.length, median_ms: median(ms), p95_ms: quantile(ms, 0.95), min_ms: Math.min(...ms), max_ms: Math.max(...ms), first_ms: state.first() };
  };
  // Time to first picture: from the page's navigation to the first frame
  // whose clock could be read, which is the first the viewer saw.
  state.first = () => (samples.length ? Math.round(samples[0].at - performance.timeOrigin) : null);
  window.gmxBench = state;
  return state;
}
