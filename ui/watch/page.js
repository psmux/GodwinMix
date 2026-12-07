// A channel's watch page: /watch/?channel=<id>&link=<watch link>&key=<viewer key>.
//
// Plays the channel's HLS watch link and shows the buttons the operator
// switched on, asking /watch/links/<channel> again every five seconds while
// the tab is visible, so a link shown or hidden reaches viewers without a
// reload.

import { drawLinks } from "./links.js";

const EVERY_MS = 5000;
const q = new URLSearchParams(location.search);
const channel = q.get("channel") || "";
const link = q.get("link") || "";
const key = q.get("key") || "";
const video = document.getElementById("watch-video");
const note = document.querySelector(".watch-note");
const below = document.querySelector(".watch-below");
const over = document.querySelector(".watch-over");

function say(text) {
  note.textContent = text;
  note.hidden = !text;
}

function hlsUrl() {
  const base = new URL(`../hls/channel/${encodeURIComponent(channel)}/${encodeURIComponent(link)}/index.m3u8`, location.href);
  if (key) base.searchParams.set("key", key);
  return base.href;
}

function play() {
  if (!channel || !link) {
    say("This watch link is missing its channel. Ask for the link again.");
    return;
  }
  const src = hlsUrl();
  if (video.canPlayType("application/vnd.apple.mpegurl")) {
    video.src = src;
    return;
  }
  const s = document.createElement("script");
  s.src = "../vendor/hls.light.min.js";
  s.onload = () => {
    if (!window.Hls || !window.Hls.isSupported()) return say("This browser cannot play the stream. Open the page in Safari or Chrome.");
    const hls = new window.Hls();
    hls.loadSource(src);
    hls.attachMedia(video);
  };
  s.onerror = () => say("The player did not load. Reload the page.");
  document.head.append(s);
}

let timer = 0;
async function refresh() {
  clearTimeout(timer);
  if (!channel) return;
  try {
    const r = await fetch(`../watch/links/${encodeURIComponent(channel)}`, { cache: "no-store" });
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
if (channel) document.title = `Watch ${channel}`;
play();
refresh();
