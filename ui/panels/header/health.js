// What the programme is and what is leaving the building, in the header:
// the picture format, and the rate every live destination is sending at
// together, worked out from the bytes the core reports for each. A glance
// says the show is healthy without opening a panel.

import { el } from "../../shell/dom.js";
import { rateMeter, fmtRate, healthOf } from "../outputs/out-meta.js";

/** "1080p30" from the canvas, or "" before the core has said. */
export function formatOf(canvas) {
  if (!canvas || !canvas.height) return "";
  const fps = Number(canvas.fps) || 0;
  return `${canvas.height}p${fps ? Math.round(fps * 100) / 100 : ""}`;
}

export function healthCluster(client) {
  const format = el("span.hdr-chip.num", { title: "The programme's picture: lines and frames a second", hidden: true });
  const out = el("span.hdr-chip.num.hdr-out", { title: "Sent to every live destination together, measured", hidden: true });
  const node = el("span.hdr-health", {}, [format, out]);
  const meters = new Map();
  client.call("core.info", {}).then((info) => {
    const f = formatOf(info && info.canvas);
    format.textContent = f;
    format.hidden = !f;
  }).catch(() => {});
  const update = (outputs) => {
    let total = 0;
    let any = false;
    let worst = null;
    for (const o of outputs || []) {
      if (!meters.has(o.id)) meters.set(o.id, rateMeter());
      const k = meters.get(o.id)(o);
      if (k !== null) [total, any] = [total + k, true];
      const how = healthOf(o);
      if (how && how.level !== "ok" && (!worst || how.level === "bad")) worst = { ...how, id: o.id };
    }
    out.textContent = any ? `OUT ${fmtRate(total)}` : "";
    out.hidden = !any;
    out.dataset.level = worst ? worst.level : "ok";
    out.title = worst ? `${worst.id}: ${worst.text}` : "Sent to every live destination together, measured";
  };
  return { node, update };
}
