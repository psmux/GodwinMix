// The ways a viewer can watch a channel, and which one to try first.
//
// Pure: no DOM, no network. The page hands in what the link offers, what
// this browser can do and what the viewer picked; this answers the order to
// try them in. Auto tries the fastest first. A way the viewer picked comes
// first, and on failure the page goes on to the slower ways after it.

export const WAYS = ["fast", "webrtc", "llhls", "hls"];
export const PICKS = ["auto", ...WAYS];
export const LABELS = { auto: "Auto", fast: "Fast", webrtc: "WebRTC", llhls: "LL-HLS", hls: "HLS" };
export const STORE_KEY = "gmx-watch-way";

/** A way's name as a person or a link may write it, or null. */
export function normal(word) {
  const w = String(word || "").toLowerCase().replace(/[-_\s]/g, "");
  if (w === "whep" || w === "rtc") return "webrtc";
  if (w === "lowlatency" || w === "ll") return "llhls";
  if (w === "ws" || w === "webcodecs") return "fast";
  return PICKS.includes(w) ? w : null;
}

/** What this browser can play, from the globals it has. */
export function abilities(g) {
  const can = new Set();
  const mse = !!(g.MediaSource || g.ManagedMediaSource);
  const native = !!g.nativeHls;
  if (mse || native) can.add("hls").add("llhls");
  if (g.RTCPeerConnection) can.add("webrtc");
  if (g.VideoDecoder && g.EncodedVideoChunk && g.WebSocket) can.add("fast");
  return can;
}

/** The ways to try, in order, for a pick. */
export function plan(pick, offered, can) {
  const usable = WAYS.filter((w) => (offered || []).includes(w) && can.has(w));
  if (!usable.length) return ["hls"];
  const p = normal(pick);
  if (!p || p === "auto" || !usable.includes(p)) return usable;
  return usable.slice(usable.indexOf(p));
}

/** The pick to start with: the link's ?mode=, then the one remembered, then Auto. */
export function firstPick(query, storage) {
  const asked = normal(query.get("mode"));
  if (asked) return asked;
  try {
    return normal(storage && storage.getItem(STORE_KEY)) || "auto";
  } catch {
    return "auto";
  }
}

export function remember(storage, pick) {
  try {
    if (storage) storage.setItem(STORE_KEY, normal(pick) || "auto");
  } catch {
    /* private browsing: the pick lasts this visit only */
  }
}

/** "0.18 s behind", or "" when there is no figure yet. */
export function behindText(seconds) {
  if (!Number.isFinite(seconds) || seconds < -0.05) return "";
  // A few ms below zero is the two clocks' disagreement, not a picture from
  // the future.
  seconds = Math.max(0, seconds);
  if (seconds < 10) return `${seconds.toFixed(2)} s behind`;
  return `${Math.round(seconds)} s behind`;
}

/** The sentence for why a way was left, shown while the next one starts. */
export function leftBecause(way, why) {
  return `${LABELS[way] || way} did not play here (${why}). Trying the next way.`;
}
