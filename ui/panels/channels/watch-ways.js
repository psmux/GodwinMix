// "Ways viewers can watch" on a channel's watch link: which of Fast,
// WebRTC, LL-HLS and HLS the watch page may use, how long an LL-HLS part
// is, and the encoder's keyframe interval beside them, since a joining
// viewer waits for the next keyframe.
//
// A new link carries the ways on its address (`hls://?ways=...`); an edit
// sends `ways` and `part_ms` to channel.destination.set, which keeps the
// rest of the address as it was. docs/how-to/choose-a-delivery-way.md.

import { el } from "../../shell/dom.js";

export const WAYS = [
  { id: "fast", name: "Fast", cost: "About a tenth of a second behind. Needs the page on https, or opened on this computer; elsewhere the page uses WebRTC." },
  { id: "webrtc", name: "WebRTC", cost: "About a tenth of a second behind. Each viewer is a connection of its own, 50 at most." },
  { id: "llhls", name: "LL-HLS", cost: "Under a second behind. Plays in any current browser and through most firewalls." },
  { id: "hls", name: "HLS", cost: "About three seconds behind. Plays everywhere, so it is always on: the others fall back to it." },
];
export const PART = { min: 100, max: 333, normal: 200 };
const NEEDS_RTC = ["fast", "webrtc"];

/** Whether this build can carry a way: Fast and WebRTC need WebRTC elements. */
export function carried(way, rtc) {
  return rtc || !NEEDS_RTC.includes(way);
}

/** What to send for the ticked ways and the part box, or `{error}`. */
export function waysAsked(ticked, part) {
  const ways = WAYS.map((w) => w.id).filter((id) => id === "hls" || ticked.includes(id));
  if (!ways.includes("llhls")) return { ways, part_ms: 0 };
  const ms = Math.round(Number(part));
  if (!(ms >= PART.min && ms <= PART.max)) return { error: `Make the LL-HLS part ${PART.min} to ${PART.max} ms.` };
  return { ways, part_ms: ms };
}

/** A new link's address, or "" when it asks for nothing past the defaults. */
export function waysServer(asked) {
  const q = [];
  if (asked.ways.length < WAYS.length) q.push(`ways=${asked.ways.join(",")}`);
  if (asked.part_ms) q.push(`part_ms=${asked.part_ms}`);
  return q.length ? `hls://?${q.join("&")}` : "";
}

/** The keyframe interval line, from the stream the link sends. */
export function keyframeLine(channel, stream = "*") {
  const live = (channel.streams || []).filter((s) => s.state === "live");
  const s = live.find((x) => stream === "*" || x.name === stream);
  const ms = s && s.video && s.video.keyframe_ms;
  if (!ms) return { text: "Keyframe interval: shown once the encoder is sending.", slow: false };
  const secs = Math.round(ms / 100) / 10;
  return { text: `The encoder sends a keyframe every ${secs} s.`, slow: ms > 1500 };
}

export const KEYFRAME_HINT = "1 s is best for low delay: a new viewer and every HLS segment wait for the next keyframe. Set it in the encoder (in OBS, Keyframe Interval 1).";

/**
 * The section. `watch` is the link's `{ways, part_ms}` (none for a new
 * link), `rtc` whether this build has WebRTC. `value()` answers waysAsked.
 */
export function waysEditor({ watch, rtc, channel, stream }) {
  const on = watch ? watch.ways : WAYS.map((w) => w.id);
  const boxes = new Map();
  const rows = WAYS.map((w) => {
    const can = carried(w.id, rtc);
    const box = el("input", { type: "checkbox", checked: can && on.includes(w.id), disabled: !can || w.id === "hls", "data-way": w.id });
    boxes.set(w.id, box);
    const cost = can ? w.cost : "Not in this build: it has no WebRTC elements.";
    return el("label.chn-way" + (can ? "" : ".off"), {}, [box, el("span", {}, [el("strong", { text: w.name }), el("span.chn-dim", { text: ` ${cost}` })])]);
  });
  const part = el("input.chn-part", { type: "number", min: PART.min, max: PART.max, step: 1, value: (watch && watch.part_ms) || PART.normal, "aria-label": "LL-HLS part length in ms" });
  const partRow = el("label.chn-way-part", {}, [el("span", { text: "LL-HLS part length" }), part, el("span.chn-dim", { text: `ms, ${PART.min} to ${PART.max}. Shorter is less delay and more requests from each viewer: 100 is about 0.65 s behind, 200 about 0.9 s.` })]);
  const key = el("p.chn-keyint");
  const hint = el("p.chn-dim", { text: KEYFRAME_HINT });
  const showPart = () => { partRow.hidden = !boxes.get("llhls").checked; };
  boxes.get("llhls").addEventListener("change", showPart);
  showPart();
  const node = el("div.chn-ways", {}, [
    el("span.chn-kicker", { text: "Ways viewers can watch" }),
    el("p.chn-dim", { text: "The watch page tries the fastest way ticked and falls back to the next." }),
    ...rows, partRow, key, hint,
  ]);
  const update = (ch) => {
    const k = keyframeLine(ch, stream);
    key.textContent = k.text;
    key.classList.toggle("slow", k.slow);
  };
  update(channel);
  return {
    node,
    update,
    value: () => waysAsked([...boxes].filter(([, b]) => b.checked).map(([id]) => id), part.value),
  };
}
