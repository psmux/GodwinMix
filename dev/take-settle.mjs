// A media file taken to Programme straight after it is added plays from the
// take: no dark placeholder, no freeze, no jump, and Preview moves evenly.
//
//   node dev/take-settle.mjs DEVTOOLS_PORT CORE_URL TOKEN SOURCE_URI [GAP_MS]
//
// SOURCE_URI is a clip made by dev/take-settle.sh: every frame carries its own
// number in twelve white or black boxes along the bottom, so what each monitor
// shows can be read as a position in the clip. The page samples the Programme
// and Preview canvases every 15 ms and reads that number.
//
// The fault this guards, seen on a Windows laptop with a 1080p H.264 file:
// Programme showed a dark placeholder for about a second after the take, then
// stood on one frame for over a second, then jumped ahead; Preview judders over
// the same two seconds. Standard library only.
const [port, base, token, uri, gapArg] = process.argv.slice(2);
const GAP_MS = Number(gapArg ?? 0);
const W = 1280, H = 720, WATCH_MS = 10000, FPS = 30;
// What a monitor may do after the take. The first picture has to come within
// MAX_DARK_MS of the take: the clip was added just before, so the decoder's
// start is in it. After that the clip must not stand still for longer than
// MAX_FREEZE_MS or move ahead of the wall clock by more than MAX_JUMP_MS.
const MAX_DARK_MS = Number(process.env.GMX_TAKE_MAX_DARK_MS ?? 1500);
const MAX_FREEZE_MS = 400, MAX_JUMP_MS = 300;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let target;
for (let i = 0; i < 100 && !target; i++) {
  try {
    const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    target = l.find((t) => t.type === "page" && t.url === "about:blank");
  } catch {}
  if (!target) await sleep(200);
}
if (!target) throw new Error(`no blank page on DevTools port ${port}`);
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r, { once: true }));
let seq = 0;
const pending = new Map();
ws.addEventListener("message", (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
});
const cdp = (method, params = {}) => new Promise((resolve, reject) => {
  const id = ++seq;
  pending.set(id, resolve);
  ws.send(JSON.stringify({ id, method, params }));
  setTimeout(() => pending.has(id) && (pending.delete(id), reject(new Error(`${method} timed out`))), 20000);
});
const api = async (path, body) => {
  const r = await fetch(base + path, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!r.ok) throw new Error(`${path}: ${r.status} ${await r.text()}`);
  return r.json();
};

// Read the frame number off each monitor every 15 ms. The boxes
// sit at x = 40 + 120 k, y = 900, 100 px square, on a 1920 x 1080 frame; a
// black strip behind them tells a real frame from a dark one.
const watch = `(() => {
  const G = window.__take = { samples: [] };
  const t0 = performance.now(); const now = () => Math.round(performance.now() - t0);
  const off = document.createElement('canvas'); const ctx = off.getContext('2d', { willReadFrequently: true });
  off.width = 192; off.height = 108;
  const luma = (d, x, y) => { const i = (y * 192 + x) * 4; return d[i] * 0.3 + d[i + 1] * 0.59 + d[i + 2] * 0.11; };
  const read = (c) => {
    ctx.drawImage(c, 0, 0, 192, 108);
    const d = ctx.getImageData(0, 0, 192, 108).data;
    let mean = 0; for (let i = 0; i < d.length; i += 16) mean += d[i] * 0.3 + d[i + 1] * 0.59 + d[i + 2] * 0.11;
    mean /= d.length / 16;
    if (mean < 40) return -1;
    if (luma(d, 100, 89) > 60) return -2;
    let n = 0;
    for (let k = 0; k < 12; k++) {
      const v = luma(d, 9 + 12 * k, 95);
      if (v > 60 && v < 190) return -2;
      if (v >= 190) n |= 1 << k;
    }
    return n;
  };
  // A timer rather than requestAnimationFrame, which a headless page with
  // nothing on screen may not run at all.
  setInterval(() => {
    for (const [name, sel] of [['programme', '.program.monitor-pane canvas'], ['preview', '.preview-frame canvas']]) {
      const c = document.querySelector(sel); if (!c || !c.width) continue;
      G.samples.push([now(), name, read(c)]);
    }
  }, 15);
  G.now = now;
})();`;

await cdp("Page.enable");
await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
await cdp("Page.addScriptToEvaluateOnNewDocument", { source: watch });
cdp("Page.navigate", { url: `${base}/#token=${token}` }).catch(() => {});
const pageNow = async () => (await cdp("Runtime.evaluate", { expression: "window.__take ? window.__take.now() : -1", returnByValue: true })).result.result.value;
for (let i = 0; i < 100 && (await pageNow().catch(() => -1)) < 0; i++) await sleep(200);
// The monitors' canvases come a while after the page: wait until both have
// been read for two seconds, so the take is watched from its first moment.
const ready = `(() => { const s = window.__take.samples; const t = window.__take.now() - 2000;
  return ['programme', 'preview'].every((n) => s.some(([at, m]) => m === n && at < t)); })()`;
for (let i = 0; i < 300; i++) {
  if ((await cdp("Runtime.evaluate", { expression: ready, returnByValue: true })).result.result.value) break;
  if (i === 299) throw new Error("the Programme and Preview monitors never appeared");
  await sleep(200);
}

// GMX_TAKE_PRESET: the core was started with the clip in its config, as an
// app start with a saved show is, so it is not added here.
const src = process.env.GMX_TAKE_PRESET ? { id: "take" } : await api("/api/v1/sources", { uri, id: "take" });
const scene = await api("/api/v1/scenes/create_from", { sources: [src.id], name: "Take" });
await api("/api/v1/scenes/preview/set", { scene: scene.id });
await sleep(GAP_MS);
const tookAt = await pageNow();
await api("/api/v1/program/take", { scene: scene.id });
await sleep(WATCH_MS);
// GMX_TAKE_SEEK: then seek the clip to that many milliseconds and watch both
// monitors land there. On 0.3.36, after an app start, Preview stayed black
// for about 12 s after the first seek.
const SEEK_MS = process.env.GMX_TAKE_SEEK ? Number(process.env.GMX_TAKE_SEEK) : null;
let seekAt = null;
if (SEEK_MS !== null) {
  seekAt = await pageNow();
  await api(`/api/sources/${src.id}/seek`, { position_ms: SEEK_MS });
  await sleep(WATCH_MS);
}
const got = JSON.parse((await cdp("Runtime.evaluate", { expression: "JSON.stringify(window.__take)", returnByValue: true })).result.result.value);

// Walk each monitor's samples from the take: when the clip first shows, the
// longest time it stood on one frame, and the furthest it moved ahead of the
// wall clock between two samples.
const failed = [];
const check = (what, ok, detail) => { console.log(`  ${what}: ${ok ? "ok" : "FAIL"} (${detail})`); if (!ok) failed.push(what); };
for (const name of ["programme", "preview"]) {
  if (seekAt !== null) {
    // Lands on the seek's frame or after it, within MAX_DARK_MS, and stays lit.
    const after = got.samples.filter(([t, n]) => n === name && t >= seekAt).map(([t, , f]) => [t - seekAt, f]);
    const landed = after.find(([, f]) => f >= (SEEK_MS * FPS) / 1000 - FPS);
    const dark = after.filter(([t, f]) => f < 0 && landed && t > landed[0]).length;
    check(`${name} shows the clip after the seek`, landed && landed[0] <= MAX_DARK_MS,
      landed ? `frame ${landed[1]} at ${landed[0]} ms` : "never");
    check(`${name} stays lit after the seek`, dark <= 3, `${dark} dark samples after it landed`);
  }
  const mine = got.samples.filter(([t, n]) => n === name && t >= tookAt && (seekAt === null || t < seekAt)).map(([t, , f]) => [t - tookAt, f]);
  const lit = mine.filter(([, f]) => f >= 0);
  const first = lit[0];
  console.log(`${name}: ${mine.length} samples, first clip frame ${first ? `${first[1]} at ${first[0]} ms` : "never"}`);
  let freeze = [0, 0, 0], jump = [0, 0, 0], stood = null;
  for (let i = 1; i < lit.length; i++) {
    const [t0, f0] = lit[i - 1], [t1, f1] = lit[i];
    if (f1 === f0) { stood ??= t0; if (t1 - stood > freeze[0]) freeze = [t1 - stood, f0, stood]; continue; }
    stood = null;
    const ahead = ((f1 - f0) * 1000) / FPS - (t1 - t0);
    if (ahead > jump[0] || f1 < f0) jump = [f1 < f0 ? Infinity : Math.round(ahead), f0, t1];
  }
  check(`${name} shows the clip soon after the take`, first && first[0] <= MAX_DARK_MS, first ? `${first[0]} ms` : "never");
  check(`${name} does not stand on one frame`, freeze[0] <= MAX_FREEZE_MS,
    `longest ${freeze[0]} ms on frame ${freeze[1]} from ${freeze[2]} ms`);
  check(`${name} does not jump`, jump[0] <= MAX_JUMP_MS, `furthest ${jump[0]} ms ahead after frame ${jump[1]} at ${jump[2]} ms`);
}
if (process.env.GMX_TAKE_DUMP) {
  (await import("node:fs")).writeFileSync(process.env.GMX_TAKE_DUMP, JSON.stringify({ tookAt, samples: got.samples }));
}
process.exit(failed.length ? 1 : 0);
