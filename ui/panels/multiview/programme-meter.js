// The programme's sound, on the programme monitor: two slim bars at the
// picture's right edge with a dB scale, as a broadcast multiviewer draws them.
// The levels are the ones the header's meter already asks for, so it costs a
// paint and nothing on the mixer.

import { el } from "../../shell/dom.js";
import { addView, dropView, meterElement, dbToPos } from "../../shell/meter.js";

const MARKS = [0, -6, -12, -20, -40];

/** The meter and a function that stops it. */
export function programmeMeter() {
  const bars = meterElement("v");
  const scale = el("div.pgm-scale", { "aria-hidden": "true" }, MARKS.map((db) =>
    el("span", { text: String(db), style: { bottom: `${(dbToPos(db) * 100).toFixed(1)}%` } })));
  const node = el("div.pgm-meter", { title: "Programme audio" }, [scale, bars]);
  addView("monitor:program", "program", bars, "v");
  return { node, off: () => dropView("monitor:program") };
}
