// Time to first picture: how long a viewer who opens the watch page waits
// before the first frame shows, for each way. Each join opens the page
// fresh, waits for the first frame whose painted clock reads (bench.js), and
// notes the time from navigation. Between joins the page sits on
// about:blank for --gap seconds.
//
// Two cases differ. A cold join is the first WebRTC or fast mode viewer of
// a link: the pipeline behind those ways is built for it. A warm join comes
// while another viewer, or one who left under a minute ago, keeps it built.
// With --gap past the minute a pipeline lingers (65 s), every join is cold;
// with a short gap, every join after the first is warm. Each gap gets up to
// --jitter seconds more at random (2 by default), so the joins do not all
// land at the same point between two keyframes.
//
//   node dev/latency/first.mjs --url '<watch page address with its key>'
//        [--ways fast,webrtc] [--joins 5] [--gap 3] [--jitter 2] [--limit 15] [--chrome <path>] [--headed] [--out file.json]
//
// Prints one JSON line per join and one per way: median, min and max in ms.

import { writeFileSync } from "node:fs";
import { open, sleep } from "./chrome.mjs";
import { median } from "../../ui/watch/clock.js";

const args = process.argv.slice(2);
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d);
const url = opt("--url");
const ways = opt("--ways", "fast,webrtc").split(",");
const joins = Number(opt("--joins", "5"));
const gap = Number(opt("--gap", "3"));
const jitter = Number(opt("--jitter", "2"));
const limit = Number(opt("--limit", "15"));
if (!url) throw new Error("give --url, the watch page's address with its key");
const { run, navigate, close } = await open({ url, chrome: opt("--chrome"), headed: args.includes("--headed") });

/** One join: ms from navigation to the first readable frame, or null. */
async function join(way) {
  const u = new URL(url);
  u.searchParams.set("mode", way);
  u.searchParams.set("bench", "1");
  await navigate(u.href);
  const until = Date.now() + limit * 1000;
  while (Date.now() < until) {
    await sleep(50);
    const got = await run(`(() => { const b = window.gmxBench; return b ? { first: b.first(), playing: window.gmxWatch && window.gmxWatch.playing() } : null; })()`);
    if (got && got.first !== null) return got;
  }
  return { first: null };
}

const results = [];
try {
  for (const way of ways) {
    const ms = [];
    for (let i = 0; i < joins; i++) {
      await navigate("about:blank");
      await sleep((gap + Math.random() * jitter) * 1000);
      const got = await join(way);
      console.log(JSON.stringify({ asked: way, join: i + 1, first_ms: got.first, playing: got.playing }));
      if (got.first !== null && got.playing === way) ms.push(got.first);
    }
    const line = { asked: way, joins, shown: ms.length, median_ms: median(ms), min_ms: Math.min(...ms), max_ms: Math.max(...ms), all_ms: ms };
    results.push(line);
    console.log(JSON.stringify(line));
  }
} finally {
  await navigate("about:blank");
  await close();
}
if (opt("--out")) writeFileSync(opt("--out"), JSON.stringify(results, null, 2));
