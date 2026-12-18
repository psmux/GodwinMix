// Measure glass to glass delay for each way of watching a channel: opens the
// watch page with ?bench=1&mode=<way> in Chrome, lets it play for --secs,
// and reads back what bench.js recorded off the clock source's cells. The
// first --settle seconds of each way are left out (start up, catching up).
//
//   node dev/latency/run.mjs --url 'http://192.0.2.10:8790/watch/?channel=bench&link=watch-link&key=...'
//        [--ways fast,webrtc,llhls,hls] [--secs 60] [--settle 5] [--chrome <path>] [--headed] [--out file.json]
//
// Prints one JSON line per way: count, median, 95th percentile, min, max (ms).

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const args = process.argv.slice(2);
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d);
const url = opt("--url");
const ways = opt("--ways", "fast,webrtc,llhls,hls").split(",");
const secs = Number(opt("--secs", "60"));
const settle = Number(opt("--settle", "5"));
const chrome = opt("--chrome", process.platform === "win32" ? "C:/Program Files/Google/Chrome/Application/chrome.exe" : "google-chrome");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
if (!url) throw new Error("give --url, the watch page's address with its key");

const profile = mkdtempSync(join(process.env.AMESH_SCRATCH || tmpdir(), "gmx-bench-chrome-"));
const port = 9300 + Math.floor(Math.random() * 500);
const flags = [
  `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, "--autoplay-policy=no-user-gesture-required",
  "--no-first-run", "--no-default-browser-check", "--disable-background-timer-throttling",
  "--disable-renderer-backgrounding", "--disable-backgrounding-occluded-windows", "--window-size=1400,1000",
  // Real host addresses in the offer instead of mDNS names: the server can
  // then send its own ICE checks first, which opens a firewall that would
  // otherwise turn the browser's away.
  "--disable-features=WebRtcHideLocalIpsWithMdns",
];
if (!args.includes("--headed")) flags.push("--headless=new");
// WebCodecs and AudioWorklet need a secure context, which plain http on a
// LAN address is not. A real page is served over HTTPS; the bench says so
// to Chrome instead of setting up a certificate.
flags.push(`--unsafely-treat-insecure-origin-as-secure=${new URL(url).origin}`);
const browser = spawn(chrome, [...flags, "about:blank"], { stdio: "ignore" });

async function page() {
  for (let i = 0; i < 100; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      const p = list.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
      if (p) return p;
    } catch { /* starting */ }
    await sleep(200);
  }
  throw new Error("Chrome never listened");
}

const target = await page();
const cdp = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((ok, no) => { cdp.onopen = ok; cdp.onerror = no; });
let id = 0;
const waiting = new Map();
cdp.onmessage = (e) => { const m = JSON.parse(e.data); if (waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } };
const send = (method, params = {}) => new Promise((ok) => { id += 1; waiting.set(id, ok); cdp.send(JSON.stringify({ id, method, params })); });
const run = async (expr) => (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result?.result?.value;

const results = [];
try {
  for (const way of ways) {
    const u = new URL(url);
    u.searchParams.set("mode", way);
    u.searchParams.set("bench", "1");
    await send("Page.navigate", { url: u.href });
    await sleep(settle * 1000);
    const since = await run("Date.now()");
    await sleep(secs * 1000);
    const got = await run(`(() => { const b = window.gmxBench; const w = window.gmxWatch && window.gmxWatch.playing();
      return b ? { ...b.summary(w, ${since}), playing: w, asked: ${JSON.stringify(way)}, shown: document.getElementById("watch-behind").textContent, log: window.gmxWatch.log.slice(-4) } : null; })()`);
    const line = got || { asked: way, error: "the page had no measurement" };
    results.push(line);
    console.log(JSON.stringify(line));
  }
} finally {
  // Browser.close takes every child process with it; a kill of the first
  // process leaves the renderers running.
  try {
    const v = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
    const b = new WebSocket(v.webSocketDebuggerUrl);
    await new Promise((ok) => { b.onopen = ok; b.onerror = ok; });
    b.send(JSON.stringify({ id: 1, method: "Browser.close" }));
    await sleep(1500);
  } catch { /* already gone */ }
  cdp.close();
  browser.kill();
  await sleep(1000);
  try { rmSync(profile, { recursive: true, force: true }); } catch { /* Chrome still closing */ }
}
if (opt("--out")) writeFileSync(opt("--out"), JSON.stringify(results, null, 2));
