// The header's live pill: what is running, counted and timed, and the way to
// stop it. Pressing it opens What is running.
//
// It knows about channels as well as the programme's outputs, because a
// channel sending a stream on to YouTube is as much "streaming" to the person
// at the desk as the programme is. It hears `channel.*` events while the page
// is open, which cost the core nothing until something changes, and reads
// `channel.list` once at open, after each event, and every ten seconds only
// while a channel is sending something.
//
// The first time the page has both answers, anything already running is
// something the person did not start from this page: left in the background
// earlier, or started from another device. That is the banner's job.

import { fmtDuration } from "../../shell/dom.js";
import { destinationsPill } from "./destinations.js";
import { runningThings, longestLive, outgoing, keptRunning } from "./running-model.js";

const REREAD_MS = 10000;

// When a page of this mixer was last open in this browser, so the banner can
// tell a stream that kept coming in while nobody was here from one that
// started since. Per origin, which is per mixer.
const SEEN = "gmx.running.seen";

function lastSeen() {
  try {
    return Number(localStorage.getItem(SEEN)) || 0;
  } catch {
    return 0;
  }
}

function noteSeen() {
  try {
    localStorage.setItem(SEEN, String(Date.now()));
  } catch {
    // No storage: an encoder that kept sending is not mentioned.
  }
}

// The panel's and the banner's look, put in once with this module rather
// than in base.css, which every page waits for.
const CSS = `.running-dialog{min-width:min(520px,94vw)}
.running-row{gap:10px;padding:8px 0;border-bottom:var(--border) solid var(--line-soft)}
.running-row .col{min-width:0;gap:2px}
.still-running{position:fixed;top:var(--header-h,44px);left:0;right:0;z-index:38;display:flex;flex-wrap:wrap;align-items:center;gap:8px;padding:8px 16px;background:var(--panel2);border-bottom:2px solid var(--live);box-shadow:0 2px 10px rgba(0,0,0,.35)}`;

function style() {
  if (document.getElementById("gmx-running-css")) return;
  const tag = document.createElement("style");
  tag.id = "gmx-running-css";
  tag.textContent = CSS;
  document.head.append(tag);
}

export function watchRunning(client, pill) {
  style();
  let channels = [];
  let read = false;
  let lastRead = 0;
  let looked = false;
  const seenBefore = lastSeen();
  let clock = { secs: undefined, at: 0 };
  const release = client.listen ? client.listen("channel.*") : () => {};

  async function load() {
    lastRead = Date.now();
    // A status pushed while nothing changed carries the live clocks as they
    // were then. The outputs are read fresh, so "for 1:56:23" is now.
    if (!looked && client.refreshOutputs) await client.refreshOutputs().catch(() => {});
    try {
      const answer = await client.call("channel.list", {});
      channels = (answer && answer.channels) || [];
    } catch {
      // A core with no channels, or one not answering: the outputs still count.
    }
    read = true;
    paint();
  }

  function paint() {
    const state = client.state || {};
    const items = runningThings(state, channels);
    const out = outgoing(items);
    const base = destinationsPill(state.direct ? state.direct.outputs : state.outputs || []);
    const sent = out.filter((i) => i.key.startsWith("channel:"));
    let text = base.text;
    if (sent.length) text = base.kind === "none" ? `${sent.length} sent on from channels` : `${base.text}, ${sent.length} from channels`;
    const live = base.kind === "live" || sent.some((i) => i.live);
    const secs = live ? longestLive(out) : undefined;
    if (secs !== clock.secs) clock = { secs, at: performance.now() };
    const along = clock.secs === undefined ? "" : " · " + fmtDuration(clock.secs + (performance.now() - clock.at) / 1000);
    pill.textContent = text + along;
    pill.title = [base.title, "Press to see everything running and stop it."].filter(Boolean).join("\n");
    pill.setAttribute("aria-label", `${text}. What is running`);
    pill.classList.toggle("live", live);
    pill.classList.toggle("failed", base.kind === "failed");
    if (state.connected) noteSeen();
    if (sent.length && Date.now() - lastRead > REREAD_MS) load();
    if (!looked && read && state.connected && state.outputs) {
      looked = true;
      const kept = keptRunning(items, seenBefore);
      if (kept.length) import("./banner.js").then((m) => m.showBanner(client, kept));
    }
  }

  // The desktop app says so when its window comes back from the background.
  const shown = () => {
    looked = false;
    load();
  };
  window.addEventListener("godwinmix-shown", shown);
  const timer = setInterval(paint, 1000);
  const offs = [
    client.onRender(() => paint()),
    client.on("event", (e) => /^channel\./.test((e && e.name) || "") && load()),
    client.on("open", () => load()),
  ];
  pill.onclick = () => import("./running.js").then((m) => m.openRunning(client));
  load();
  return () => {
    release();
    clearInterval(timer);
    window.removeEventListener("godwinmix-shown", shown);
    for (const off of offs) off();
  };
}
