// A destination row's small furniture: a mark for the platform it goes to,
// and the rate it is sending at, worked out from the bytes the core reports.
//
// The marks are simple drawings of our own, not the platforms' logos, so a
// row reads at a glance without the page carrying anybody's trademark.

import { el } from "../../shell/dom.js";

const NS = "http://www.w3.org/2000/svg";

/** Each mark as SVG path data on a 16 by 16 box, drawn in currentColor. */
const MARKS = {
  youtube: "M2 5.2C2 4 3 3 4.2 3h7.6C13 3 14 4 14 5.2v5.6c0 1.2-1 2.2-2.2 2.2H4.2C3 13 2 12 2 10.8zM6.6 5.6v4.8L10.6 8z",
  twitch: "M3 2h11v7.5L10.5 13H8l-2 2H4.5v-2H3zm2 1.5v7.5h2v1.5L8.5 11H10l2.5-2.5V3.5zM7.5 5.5H9v3H7.5zm3 0H12v3h-1.5z",
  facebook: "M8 1.5a6.5 6.5 0 0 0-1 12.92V9.8H5.4V8H7V6.6C7 5 8 4.1 9.4 4.1c.7 0 1.4.1 1.4.1v1.6H10c-.8 0-1 .5-1 1V8h1.7l-.3 1.8H9v4.62A6.5 6.5 0 0 0 8 1.5z",
  record: "M8 3a5 5 0 1 1 0 10A5 5 0 0 1 8 3zm0 2.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
  stream: "M8 6.6a1.4 1.4 0 1 1 0 2.8 1.4 1.4 0 0 1 0-2.8zM4.6 4.2l1 1a4 4 0 0 0 0 5.6l-1 1a5.4 5.4 0 0 1 0-7.6zm6.8 0a5.4 5.4 0 0 1 0 7.6l-1-1a4 4 0 0 0 0-5.6zM2.6 2.2l1 1a6.8 6.8 0 0 0 0 9.6l-1 1a8.2 8.2 0 0 1 0-11.6zm10.8 0a8.2 8.2 0 0 1 0 11.6l-1-1a6.8 6.8 0 0 0 0-9.6z",
};

const HOSTS = [
  ["youtube", ["youtube.com", "youtu.be"]],
  ["twitch", ["twitch.tv", "live-video.net"]],
  ["facebook", ["facebook.com", "fbcdn.net"]],
];

/** Which mark an output gets, from its type and the host the core shows. */
export function markOf(output) {
  const type = String((output && output.type) || "");
  if (type.startsWith("record/")) return "record";
  const host = String((output && output.uri_host) || "").toLowerCase();
  for (const [id, hosts] of HOSTS) if (hosts.some((h) => host.includes(h))) return id;
  return "stream";
}

/** The mark as a small square, labelled for a screen reader by the row's name. */
export function platformIcon(output) {
  const mark = markOf(output);
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(NS, "path");
  path.setAttribute("d", MARKS[mark]);
  path.setAttribute("fill", "currentColor");
  path.setAttribute("fill-rule", "evenodd");
  svg.appendChild(path);
  return el("span.out-icon", { "data-mark": mark }, [svg]);
}

/**
 * A rate from successive `bytes_out` readings. Returns kilobits a second, or
 * null until two readings a useful distance apart have been seen, and null
 * again once the output stops being live.
 */
export function rateMeter(now = () => performance.now()) {
  let last = null;
  let kbps = null;
  return (output) => {
    const bytes = output && typeof output.bytes_out === "number" ? output.bytes_out : null;
    if (bytes === null || output.state !== "live") {
      last = null;
      kbps = null;
      return null;
    }
    const t = now();
    if (last && bytes >= last.bytes && t - last.t >= 500) {
      kbps = Math.round(((bytes - last.bytes) * 8) / (t - last.t));
      last = { bytes, t };
    } else if (!last || bytes < last.bytes) {
      last = { bytes, t };
    }
    return kbps;
  };
}

/** "6.2 Mb/s" or "850 kb/s". */
export function fmtRate(kbps) {
  if (kbps === null || kbps === undefined) return "";
  return kbps >= 1000 ? `${(kbps / 1000).toFixed(1)} Mb/s` : `${kbps} kb/s`;
}

/** Buffer depths, in seconds, past which a live output is behind. */
const BEHIND_S = 1;
const FAR_BEHIND_S = 3;

/**
 * How a live output is doing, in one word and a level ("ok", "warn", "bad"),
 * from what the core already reports: the encoder's backlog, whether the
 * governor has shed it, and the reconnects. Null when it is not live.
 */
export function healthOf(output) {
  if (!output || output.state !== "live") return null;
  const queue = Number(output.queue_secs) || 0;
  if (output.shed) return { level: "warn", text: "Shed to keep the show on air" };
  if (queue >= FAR_BEHIND_S) return { level: "bad", text: `Far behind, ${queue.toFixed(1)} s waiting` };
  if (queue >= BEHIND_S) return { level: "warn", text: `Behind, ${queue.toFixed(1)} s waiting` };
  if ((output.reconnects || 0) > 0) return { level: "ok", text: `Healthy, came back ${output.reconnects}×` };
  return { level: "ok", text: "Healthy" };
}
