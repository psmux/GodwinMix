// Chrome on a DevTools port, for the latency scripts: open(), then
// navigate(url) and run(expr) on its one page, and close() to take every
// Chrome process down with it.

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function open({ url, chrome, headed }) {
  const profile = mkdtempSync(join(process.env.AMESH_SCRATCH || tmpdir(), "gmx-bench-chrome-"));
  const port = 9300 + Math.floor(Math.random() * 500);
  const flags = [
    `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, "--autoplay-policy=no-user-gesture-required",
    "--no-first-run", "--no-default-browser-check", "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding", "--disable-backgrounding-occluded-windows", "--window-size=1400,1000",
    // Real host addresses in the offer instead of mDNS names: the server can
    // then send its own ICE checks first, which opens a firewall that would
    // otherwise turn the browser's away. No back and forward cache: a page
    // left for about:blank would keep its WebSocket open there, and the
    // next join would find the pipeline still built.
    "--disable-features=WebRtcHideLocalIpsWithMdns,BackForwardCache",
  ];
  if (!headed) flags.push("--headless=new");
  // WebCodecs and AudioWorklet need a secure context, which plain http on a
  // LAN address is not. A real page is served over HTTPS; the bench says so
  // to Chrome instead of setting up a certificate.
  flags.push(`--unsafely-treat-insecure-origin-as-secure=${new URL(url).origin}`);
  const bin = chrome || (process.platform === "win32" ? "C:/Program Files/Google/Chrome/Application/chrome.exe" : "google-chrome");
  const browser = spawn(bin, [...flags, "about:blank"], { stdio: "ignore" });
  const target = await page(port);
  const cdp = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, no) => { cdp.onopen = ok; cdp.onerror = no; });
  let id = 0;
  const waiting = new Map();
  cdp.onmessage = (e) => { const m = JSON.parse(e.data); if (waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } };
  const send = (method, params = {}) => new Promise((ok) => { id += 1; waiting.set(id, ok); cdp.send(JSON.stringify({ id, method, params })); });
  const run = async (expr) => (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result?.result?.value;
  const navigate = (u) => send("Page.navigate", { url: u });
  const close = async () => {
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
  };
  return { run, navigate, close };
}

async function page(port) {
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
