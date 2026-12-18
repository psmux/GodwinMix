// Measure glass to glass delay for each way of watching a channel: opens the
// watch page with ?bench=1&mode=<way> in Chrome, lets it play for --secs,
// and reads back what bench.js recorded off the clock source's cells. The
// first --settle seconds of each way are left out (start up, catching up).
//
//   node dev/latency/run.mjs --url 'http://192.0.2.10:8790/watch/?channel=bench&link=watch-link&key=...'
//        [--ways fast,webrtc,llhls,hls] [--secs 60] [--settle 5] [--chrome <path>] [--headed] [--out file.json]
//
// Prints one JSON line per way: count, median, 95th percentile, min, max (ms).

import { writeFileSync } from "node:fs";
import { open, sleep } from "./chrome.mjs";

const args = process.argv.slice(2);
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d);
const url = opt("--url");
const ways = opt("--ways", "fast,webrtc,llhls,hls").split(",");
const secs = Number(opt("--secs", "60"));
const settle = Number(opt("--settle", "5"));
if (!url) throw new Error("give --url, the watch page's address with its key");
const { run, navigate, close } = await open({ url, chrome: opt("--chrome"), headed: args.includes("--headed") });

const results = [];
try {
  for (const way of ways) {
    const u = new URL(url);
    u.searchParams.set("mode", way);
    u.searchParams.set("bench", "1");
    await navigate(u.href);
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
  await close();
}
if (opt("--out")) writeFileSync(opt("--out"), JSON.stringify(results, null, 2));
