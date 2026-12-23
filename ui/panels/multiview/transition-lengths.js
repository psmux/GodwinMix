// How long Take runs, on the bar itself: the same lengths the transition
// sheet offers, one press each, so a change of pace never needs the sheet.

import { el } from "../../shell/dom.js";
import { DURATIONS } from "./transition-state.js";

/** The row and the paint that keeps it in step with the transition. */
export function lengthRow(state) {
  const row = el("div.tp-quick-lengths", { role: "group", "aria-label": "Transition length" });
  const paint = () => {
    const k = state.kind();
    row.replaceChildren(...DURATIONS.map(([ms, text]) => el("button.btn.tp-quick-length", {
      type: "button",
      text: text.replace(" s", ""),
      title: k.ownMs ? `This transition runs for its own ${state.lengthText()}` : `Take over ${text}`,
      "aria-label": `Length ${text}`,
      "aria-pressed": String(!k.ownMs && state.ms() === ms),
      disabled: Boolean(k.ownMs),
      onclick: () => state.set({ ms }),
    })));
  };
  return { el: row, paint };
}
