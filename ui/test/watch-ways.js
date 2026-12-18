// The watch page's ways: which one Auto tries first, where a failure goes
// next, what is remembered, the delay figure, and the measurement and wire
// formats the players read. Pure functions, no server.

export async function watchWayTests(test, eq, ok) {
  const ways = await import("../watch/ways.js");
  const clock = await import("../watch/clock.js");
  const bench = await import("../watch/bench.js");
  const { hlsConfig } = await import("../watch/play-hls.js");
  const { delayFrom, tighten } = await import("../watch/play-webrtc.js");
  const { parseFrame } = await import("../watch/play-fast.js");
  const all = new Set(["fast", "webrtc", "llhls", "hls"]);
  const offered = ["fast", "webrtc", "llhls", "hls"];

  test("Auto tries the fastest way first and every slower one after", () => {
    eq(ways.plan("auto", offered, all), ["fast", "webrtc", "llhls", "hls"]);
    eq(ways.plan("auto", ["webrtc", "hls"], all), ["webrtc", "hls"], "only what the link offers");
  });

  test("a picked way comes first and falls back only to slower ways", () => {
    eq(ways.plan("webrtc", offered, all), ["webrtc", "llhls", "hls"]);
    eq(ways.plan("fast", offered, all), ["fast", "webrtc", "llhls", "hls"], "Fast falls back to WebRTC");
    eq(ways.plan("hls", offered, all), ["hls"]);
  });

  test("a way the browser or the link lacks is skipped, and HLS is the floor", () => {
    const noCodecs = new Set(["webrtc", "llhls", "hls"]);
    eq(ways.plan("fast", offered, noCodecs), ["webrtc", "llhls", "hls"], "no WebCodecs: Fast is not tried");
    eq(ways.plan("fast", ["llhls", "hls"], all), ["llhls", "hls"], "the operator switched Fast off");
    eq(ways.plan("auto", [], new Set()), ["hls"]);
  });

  test("what the browser can do comes from the globals it has", () => {
    const can = ways.abilities({ MediaSource: 1, RTCPeerConnection: 1, VideoDecoder: 1, EncodedVideoChunk: 1, WebSocket: 1 });
    eq([...can].sort(), ["fast", "hls", "llhls", "webrtc"]);
    eq([...ways.abilities({ nativeHls: true })].sort(), ["hls", "llhls"], "Safari on an iPhone: its own player");
    ok(!ways.abilities({ MediaSource: 1, WebSocket: 1 }).has("fast"), "no decoder, no Fast");
  });

  test("the link's ?mode= wins, then the remembered pick, then Auto", () => {
    const store = new Map();
    const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) };
    eq(ways.firstPick(new URLSearchParams(""), storage), "auto");
    ways.remember(storage, "WebRTC");
    eq(ways.firstPick(new URLSearchParams(""), storage), "webrtc");
    eq(ways.firstPick(new URLSearchParams("mode=ll-hls"), storage), "llhls");
    eq(ways.firstPick(new URLSearchParams("mode=whep"), storage), "webrtc");
    eq(ways.firstPick(new URLSearchParams("mode=nonsense"), storage), "webrtc", "a word that is no way is ignored");
    const broken = { getItem: () => { throw new Error("denied"); }, setItem: () => { throw new Error("denied"); } };
    eq(ways.firstPick(new URLSearchParams(""), broken), "auto", "storage refused: Auto");
    ways.remember(broken, "fast");
  });

  test("the delay figure reads as seconds behind, and says nothing without one", () => {
    eq(ways.behindText(0.183), "0.18 s behind");
    eq(ways.behindText(12.4), "12 s behind");
    eq(ways.behindText(NaN), "");
    eq(ways.behindText(-1), "");
    eq(ways.behindText(-0.004), "0.00 s behind", "the clocks disagreeing by a few ms");
    ok(ways.leftBecause("webrtc", "ICE failed").startsWith("WebRTC did not play here (ICE failed)"));
  });

  test("the median and 95th percentile of the samples", () => {
    const xs = Array.from({ length: 100 }, (_, i) => i + 1);
    eq(clock.median(xs), 50);
    eq(clock.quantile(xs, 0.95), 95);
    ok(Number.isNaN(clock.median([])));
  });

  test("the server's clock is taken from the shortest round trip", () => {
    const a = clock.better(null, 1000, 1100, 2_000_050_000);
    eq(a, { rtt: 100, offset: 2_000_050 - 1050 });
    eq(clock.better(a, 2000, 2010, 3_000_000_000).rtt, 10);
    eq(clock.better(a, 2000, 2500, 3_000_000_000), a, "a slower answer is not kept");
  });

  test("the clock source's cells read back to the time, and a broken check is refused", () => {
    const ms = 1_766_000_123_456 % 2 ** bench.BITS;
    const bits = [];
    for (let i = bench.BITS - 1; i >= 0; i--) bits.push(Math.floor(ms / 2 ** i) % 2);
    const check = bench.sumNibbles(ms);
    for (let i = 3; i >= 0; i--) bits.push((check >> i) & 1);
    const light = bits.map((b) => (b ? 235 : 16));
    eq(bench.decodeCells(light), ms);
    light[3] = light[3] > 128 ? 16 : 235;
    eq(bench.decodeCells(light), null);
  });

  test("LL-HLS sits a few parts behind the edge, plain HLS keeps hls.js's own", () => {
    const low = hlsConfig(true, 200);
    eq([low.lowLatencyMode, low.liveSyncDuration], [true, 0.6]);
    ok(low.liveMaxLatencyDuration > low.liveSyncDuration);
    eq(hlsConfig(true, 0).liveSyncDuration, 0.999);
    eq(hlsConfig(true, 100).liveSyncDuration, 0.45, "never under 0.45 s: tighter stalled across a LAN");
    eq(hlsConfig(false, 200).lowLatencyMode, false);
  });

  test("WebRTC receivers are held to no added delay", () => {
    const r = [{ jitterBufferTarget: 500, playoutDelayHint: 1 }, {}];
    tighten(r);
    eq(r[0], { jitterBufferTarget: 0, playoutDelayHint: 0 });
    eq(r[1], {}, "a browser without the knobs is left alone");
  });

  test("the WebRTC delay comes from the sender's clock when given, else what is held", () => {
    const stats = new Map([
      ["v", { type: "inbound-rtp", kind: "video", estimatedPlayoutTimestamp: 2208988800000 + 9_900, jitterBufferDelay: 3, jitterBufferEmittedCount: 100 }],
      ["p", { type: "candidate-pair", nominated: true, currentRoundTripTime: 0.004 }],
    ]);
    eq(Math.round(delayFrom(stats, 10_000) * 1000), 100);
    delete stats.get("v").estimatedPlayoutTimestamp;
    eq(Math.round(delayFrom(stats, 10_000) * 1000), 32, "30 ms held, half of a 4 ms round trip");
  });

  test("a fast mode frame's header reads back", () => {
    const buf = new ArrayBuffer(20);
    const v = new DataView(buf);
    v.setUint8(0, 1);
    v.setUint8(1, 1);
    v.setBigUint64(2, 33_000n);
    v.setBigUint64(10, 1_766_000_000_000_000n);
    v.setUint8(18, 0x65);
    const f = parseFrame(buf);
    eq([f.kind, f.key, f.pts, f.wall, f.data.length, f.data[0]], [1, true, 33_000, 1_766_000_000_000_000, 2, 0x65]);
  });
}
