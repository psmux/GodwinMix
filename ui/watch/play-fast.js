// The fast mode: the server's encoded frames over a WebSocket, decoded
// with WebCodecs and drawn the moment the decoder hands them back. There is
// no jitter buffer; the sound has a 30 ms ring of its own (fast-audio.js).
//
// A viewer starts on the newest keyframe: the server sends the frames since
// it, all of them are decoded and the newest is what shows. A viewer that
// falls more than MAX_BEHIND behind asks the server to skip to the next
// keyframe. Frames are one binary message each: kind, flags, presentation
// time and the server's clock (both microseconds), then the frame.

import { better } from "./clock.js";

const HEADER = 18;
const MAX_BEHIND = 0.5;
const MAX_QUEUE = 8;
const STALL_MS = 4000;

/** The header of one frame message. */
export function parseFrame(buf) {
  const v = new DataView(buf);
  return {
    kind: v.getUint8(0),
    key: (v.getUint8(1) & 1) === 1,
    pts: Number(v.getBigUint64(2)),
    wall: Number(v.getBigUint64(10)),
    data: new Uint8Array(buf, HEADER),
  };
}

/** Whether this browser can decode `codec` with WebCodecs. */
export async function canDecode(codec) {
  if (!window.VideoDecoder) return false;
  try {
    return (await VideoDecoder.isConfigSupported({ codec, optimizeForLatency: true })).supported;
  } catch {
    return false;
  }
}

class Sound {
  constructor() {
    this.ctx = null;
    this.node = null;
    this.decoder = null;
  }

  async start() {
    if (this.ctx || !window.AudioDecoder || !window.AudioWorkletNode) return;
    const ctx = new AudioContext({ latencyHint: "interactive", sampleRate: 48000 });
    this.ctx = ctx;
    await ctx.audioWorklet.addModule(new URL("fast-audio.js", import.meta.url));
    this.node = new AudioWorkletNode(ctx, "gmx-fast-audio", { outputChannelCount: [2] });
    this.node.connect(ctx.destination);
    this.decoder = new AudioDecoder({
      output: (d) => {
        const planes = [];
        for (let c = 0; c < Math.min(2, d.numberOfChannels); c++) {
          const p = new Float32Array(d.numberOfFrames);
          d.copyTo(p, { planeIndex: c, format: "f32-planar" });
          planes.push(p);
        }
        this.node.port.postMessage({ planes, frames: d.numberOfFrames }, planes.map((p) => p.buffer));
        d.close();
      },
      error: () => {},
    });
    this.decoder.configure({ codec: "opus", sampleRate: 48000, numberOfChannels: 2 });
  }

  feed(f) {
    if (!this.decoder || this.decoder.state !== "configured" || this.ctx.state !== "running") return;
    this.decoder.decode(new EncodedAudioChunk({ type: "key", timestamp: f.pts, data: f.data }));
  }

  stop() {
    try {
      this.decoder?.close();
    } catch {
      /* closed */
    }
    this.ctx?.close();
  }
}

/** Play the fast mode socket `url` onto a canvas in `stage`. */
export async function playFast(stage, video, url, { offset, fail, drawn }) {
  if (!window.VideoDecoder || !window.WebSocket) throw new Error("this browser has no WebCodecs");
  const canvas = document.createElement("canvas");
  canvas.className = "watch-canvas";
  const g = canvas.getContext("2d", { alpha: false, desynchronized: true, willReadFrequently: !!drawn });
  const sound = new Sound();
  let decoder = null;
  let waiting = true;
  let failed = false;
  let lastWall = 0;
  let lastDrawn = 0;
  let behind = NaN;
  let best = null;
  const walls = new Map();
  const ws = new WebSocket(url);
  ws.binaryType = "arraybuffer";
  const giveUp = (why) => {
    if (failed) return;
    failed = true;
    fail(why);
  };
  const serverNow = () => Date.now() + (best ? best.offset : offset());

  const draw = (frame) => {
    if (canvas.width !== frame.displayWidth) canvas.width = frame.displayWidth;
    if (canvas.height !== frame.displayHeight) canvas.height = frame.displayHeight;
    g.drawImage(frame, 0, 0);
    const wall = walls.get(frame.timestamp);
    walls.delete(frame.timestamp);
    frame.close();
    lastDrawn = Date.now();
    if (wall) behind = (serverNow() - wall / 1000) / 1000;
    if (drawn) drawn(canvas, g);
  };

  const setUp = async (hello) => {
    if (!hello.video || decoder) return;
    if (!(await canDecode(hello.video.codec))) return giveUp(`this browser cannot decode ${hello.video.codec}`);
    decoder = new VideoDecoder({ output: draw, error: (e) => giveUp(`the decoder stopped: ${e.message}`) });
    decoder.configure({ codec: hello.video.codec, optimizeForLatency: true });
    if (hello.audio) sound.start().catch(() => {});
  };

  const take = (f) => {
    if (f.kind === 2) return sound.feed(f);
    if (!decoder || decoder.state !== "configured") return;
    if (waiting && !f.key) return;
    waiting = false;
    if (decoder.decodeQueueSize > MAX_QUEUE || behind > MAX_BEHIND) {
      waiting = true;
      behind = NaN;
      ws.send(JSON.stringify({ type: "skip" }));
      if (!f.key) return;
      waiting = false;
    }
    walls.set(f.pts, f.wall);
    if (walls.size > 300) walls.delete(walls.keys().next().value);
    decoder.decode(new EncodedVideoChunk({ type: f.key ? "key" : "delta", timestamp: f.pts, data: f.data }));
    lastWall = f.wall;
  };

  ws.onmessage = (e) => {
    if (typeof e.data !== "string") return take(parseFrame(e.data));
    const m = JSON.parse(e.data);
    if (m.type === "hello") setUp(m);
    if (m.type === "pong") best = better(best, m.t, Date.now(), m.server_us);
  };
  ws.onclose = () => giveUp("the server closed the connection");
  await new Promise((ok, no) => {
    ws.onopen = ok;
    ws.onerror = () => no(new Error("the fast mode connection was refused"));
  });
  video.hidden = true;
  video.pause();
  stage.prepend(canvas);
  const ping = () => ws.readyState === 1 && ws.send(JSON.stringify({ type: "ping", t: Date.now() }));
  ping();
  const opened = Date.now();
  const timer = setInterval(() => {
    ping();
    if (Date.now() - Math.max(lastDrawn, opened) > STALL_MS) giveUp("no picture for four seconds");
  }, 1000);
  const unmute = () => sound.ctx?.resume();
  canvas.addEventListener("click", unmute);
  const stop = () => {
    failed = true;
    clearInterval(timer);
    ws.onclose = null;
    ws.close();
    try {
      decoder?.close();
    } catch {
      /* closed */
    }
    sound.stop();
    canvas.remove();
    video.hidden = false;
  };
  return { stop, behind: () => behind, unmute, canvas, lastWall: () => lastWall };
}
