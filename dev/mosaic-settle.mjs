// The multiview width request settles and the monitors stay lit, in a real
// browser at a laptop's 125% display scaling.
//
//   node dev/mosaic-settle.mjs DEVTOOLS_PORT CORE_URL TOKEN SOURCE_URI
//
// The defect this guards: each panel asks for the mosaic at its own width
// times the grid's columns. When the core rebuilt the mosaic on a size change
// it announced an empty grid first, the panels read that as one column and
// asked for half the width, the rebuilt grid had two columns again and they
// asked for double. At a devicePixelRatio of 1.25 that loop ran for seconds
// after a source was added and Preview and Programme were black the whole
// time, while the media itself played on.
//
// Opens the UI over the DevTools protocol (Chrome started by dev/mosaic-settle.sh),
// adds a media source over the API, arms it, takes it and watches for 15 s,
// three times over. Fails
// when the layout keeps changing after the add or a monitor goes black after
// the take. Standard library only.
const [port, base, token, uri] = process.argv.slice(2);
const DPR = 1.25, W = 1093, H = 560, WATCH_MS = 15000, ROUNDS = 3;
const MAX_LAYOUTS_AFTER_ADD = 8, MAX_BLACK_MS = 500;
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

// Count every grid the core announces and sample the two monitors ten times
// a second: the mean brightness of what each canvas shows.
const watch = `(() => {
  const G = window.__settle = { layouts: [], samples: [] };
  const t0 = performance.now(); const now = () => Math.round(performance.now() - t0);
  const send = WebSocket.prototype.send;
  WebSocket.prototype.send = function (d) {
    if (!this.__settle) { this.__settle = 1; this.addEventListener('message', (e) => {
      if (typeof e.data === 'string' && e.data.includes('"event/multiview.layout"')) {
        try { const p = JSON.parse(e.data).params; G.layouts.push([now(), p.width, (p.cells || []).length]); } catch {}
      }
    }); }
    return send.call(this, d);
  };
  const off = document.createElement('canvas'); const ctx = off.getContext('2d', { willReadFrequently: true });
  setInterval(() => {
    for (const [name, sel] of [['programme', '.program.monitor-pane canvas'], ['preview', '.preview-frame canvas']]) {
      const c = document.querySelector(sel); if (!c || !c.width) continue;
      off.width = 96; off.height = 54; ctx.drawImage(c, 0, 0, 96, 54);
      const d = ctx.getImageData(0, 0, 96, 54).data; let s = 0;
      for (let i = 0; i < d.length; i += 4) s += d[i] * 0.3 + d[i + 1] * 0.59 + d[i + 2] * 0.11;
      G.samples.push([now(), name, s / (d.length / 4)]);
    }
  }, 100);
  G.now = now;
})();`;

await cdp("Page.enable");
await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: DPR, mobile: false });
await cdp("Page.addScriptToEvaluateOnNewDocument", { source: watch });
cdp("Page.navigate", { url: `${base}/#token=${token}` }).catch(() => {});
const pageNow = async () => (await cdp("Runtime.evaluate", { expression: "window.__settle ? window.__settle.now() : -1", returnByValue: true })).result.result.value;
for (let i = 0; i < 100 && (await pageNow().catch(() => -1)) < 0; i++) await sleep(200);
await sleep(6000);

// Three rounds: each new file source gets its cell a moment after it is added,
// and each of those is a fresh chance for the loop to start. One round alone
// caught it about two runs in three.
const rounds = [];
for (let i = 0; i < ROUNDS; i++) {
  const addedAt = await pageNow();
  const src = await api("/api/v1/sources", { uri, id: `settle${i}` });
  const scene = await api("/api/v1/scenes/create_from", { sources: [src.id], name: `Settle ${i}` });
  await api("/api/v1/scenes/preview/set", { scene: scene.id });
  await sleep(2000);
  const tookAt = await pageNow();
  await api("/api/v1/program/take", { scene: scene.id });
  await sleep(WATCH_MS);
  rounds.push({ addedAt, tookAt, endAt: await pageNow() });
}

const got = JSON.parse((await cdp("Runtime.evaluate", { expression: "JSON.stringify(window.__settle)", returnByValue: true })).result.result.value);
const failed = [];
const check = (what, ok, detail) => { console.log(`  ${what}: ${ok ? "ok" : "FAIL"} (${detail})`); if (!ok) failed.push(what); };
rounds.forEach(({ addedAt, tookAt, endAt }, i) => {
  const after = got.layouts.filter(([t]) => t >= addedAt && t < endAt);
  check(`round ${i + 1}: the grid settles after a source is added`, after.length <= MAX_LAYOUTS_AFTER_ADD,
    `${after.length} layouts, widths ${after.map((l) => l[1]).join(" ")}`);
  // Preview is armed with the add and Programme gets it with the take; each
  // has two seconds to show its first picture.
  const from = { preview: addedAt + 2000, programme: tookAt + 2000 };
  for (const name of ["preview", "programme"]) {
    const mine = got.samples.filter(([t, n]) => n === name && t >= from[name] && t < endAt);
    const black = mine.filter(([, , mean]) => mean < 18).length * 100;
    check(`round ${i + 1}: ${name} stays lit`, mine.length > 50 && black <= MAX_BLACK_MS, `${black} ms black in ${mine.length} samples`);
  }
});
process.exit(failed.length ? 1 : 0);
