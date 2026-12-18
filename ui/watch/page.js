// A channel's watch page: /watch/?channel=<id>&link=<watch link>&key=<viewer key>.
//
// Plays the link the fastest way this browser and the link allow, or the
// way the viewer picked (the control under the player, remembered in this
// browser, or ?mode=fast|webrtc|llhls|hls on the link for embeds). A way
// that fails hands over to the next slower one without the viewer doing
// anything. The figure beside the control is how far behind the server's
// clock the picture on screen is.
//
// It also shows the buttons the operator switched on, asking
// /watch/links/<channel> again every five seconds while the tab is visible.

import { drawLinks } from "./links.js";
import { serverOffset } from "./clock.js";
import { abilities, behindText, firstPick, LABELS, leftBecause, normal, PICKS, plan, remember } from "./ways.js";

const EVERY_MS = 5000;
const q = new URLSearchParams(location.search);
const channel = q.get("channel") || "";
const link = q.get("link") || "";
const key = q.get("key") || "";
const video = document.getElementById("watch-video");
const stage = document.querySelector(".watch-stage");
const note = document.querySelector(".watch-note");
const below = document.querySelector(".watch-below");
const over = document.querySelector(".watch-over");
const picker = document.getElementById("watch-way");
const figure = document.getElementById("watch-behind");
const enc = encodeURIComponent;

const log = [];
function say(text) {
  if (text) log.push(`${new Date().toISOString().slice(11, 23)} ${text}`);
  note.textContent = text;
  note.hidden = !text;
}

function url(path, ws) {
  const u = new URL(`../${path}/channel/${enc(channel)}/${enc(link)}${path === "hls" ? "/index.m3u8" : ""}`, location.href);
  if (key) u.searchParams.set("key", key);
  if (ws) u.protocol = u.protocol === "https:" ? "wss:" : "ws:";
  return u.href;
}

let offer = { ways: ["hls"], part_ms: 0 };
let offset = 0;
let playing = null;
let session = 0;
let bench = null;

async function start(pick) {
  const mine = ++session;
  playing?.stop();
  playing = null;
  const w = window;
  const globals = { MediaSource: w.MediaSource, ManagedMediaSource: w.ManagedMediaSource, RTCPeerConnection: w.RTCPeerConnection };
  Object.assign(globals, { VideoDecoder: w.VideoDecoder, EncodedVideoChunk: w.EncodedVideoChunk, WebSocket: w.WebSocket });
  const can = abilities({ ...globals, nativeHls: video.canPlayType("application/vnd.apple.mpegurl") !== "" });
  const order = plan(pick, offer.ways, can);
  for (const way of order) {
    if (mine !== session) return;
    stage.dataset.way = way;
    const fail = (why) => {
      if (mine !== session) return;
      say(leftBecause(way, why));
      startFrom(order, way, mine);
    };
    try {
      playing = await open(way, fail);
      if (mine !== session) return playing.stop();
      stage.dataset.playing = way;
      say("");
      return;
    } catch (e) {
      say(leftBecause(way, e.message || "it would not start"));
    }
  }
}

/** After `way` failed: the slower ways after it. */
function startFrom(order, way, mine) {
  playing?.stop();
  playing = null;
  const rest = order.slice(order.indexOf(way) + 1);
  if (!rest.length) return say("The stream is not playing. It may not be live yet; the page tries again in five seconds.") || setTimeout(() => mine === session && start(picker.value), 5000);
  start(rest[0]).then(() => {});
}

async function open(way, fail) {
  const o = () => offset;
  if (way === "fast") {
    const { playFast } = await import("./play-fast.js");
    return playFast(stage, video, url("fast", true), { offset: o, fail, drawn: bench?.drawn });
  }
  if (way === "webrtc") {
    const { playWebrtc } = await import("./play-webrtc.js");
    return playWebrtc(video, url("whep"), { offset: o, fail });
  }
  const { playHls } = await import("./play-hls.js");
  return playHls(video, url("hls"), { low: way === "llhls", partMs: offer.part_ms, offset: o, fail });
}

function drawPicker() {
  picker.replaceChildren(...PICKS.filter((p) => p === "auto" || offer.ways.includes(p)).map((p) => new Option(LABELS[p], p)));
  const first = firstPick(q, localStorage);
  picker.value = [...picker.options].some((o) => o.value === first) ? first : "auto";
  picker.onchange = () => {
    remember(localStorage, picker.value);
    start(picker.value);
  };
}

setInterval(() => {
  const s = playing?.behind();
  figure.textContent = behindText(s);
  if (bench && playing) bench.way = stage.dataset.playing;
}, 500);

async function boot() {
  if (!channel || !link) return say("This watch link is missing its channel. Ask for the link again.");
  document.title = `Watch ${channel}`;
  try {
    const r = await fetch(`../watch/ways/${enc(channel)}/${enc(link)}`, { cache: "no-store" });
    if (r.ok) offer = await r.json();
  } catch {
    /* an older server: HLS only */
  }
  offset = await serverOffset("../watch/clock");
  if (q.get("bench") === "1") bench = (await import("./bench.js")).startBench(video, () => offset);
  drawPicker();
  start(picker.value);
}

let timer = 0;
async function refresh() {
  clearTimeout(timer);
  if (!channel) return;
  try {
    const r = await fetch(`../watch/links/${enc(channel)}`, { cache: "no-store" });
    if (r.ok) drawLinks(document, below, over, (await r.json()).links);
  } catch {
    /* the next ask tries again; the picture keeps playing meanwhile */
  }
  if (!document.hidden) timer = setTimeout(refresh, EVERY_MS);
}

document.addEventListener("visibilitychange", () => {
  if (!document.hidden) refresh();
  else clearTimeout(timer);
});
window.addEventListener("online", () => start(picker.value));
window.gmxWatch = { log, now: () => playing, start: (w) => start(normal(w) || "auto"), playing: () => stage.dataset.playing, behind: () => playing?.behind() };
boot();
refresh();
