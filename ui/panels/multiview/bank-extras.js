// Two small things on the take bar: the transition Take will run, written
// under its name, and Black, the last control on a switcher's bank.

import { el } from "../../shell/dom.js";
import { errorToast } from "../../shell/toast.js";

/** Keeps the Take button's data-next in step with the picker, so the next
 * transition is never a guess. */
export function nameNext(button, picker) {
  const paint = () => { button.dataset.next = picker.describe(); };
  picker.state.onChange(paint);
  paint();
}

/** Black: set apart from Take, one press, and the programme cuts to nothing.
 * It does nothing on a page with no client. */
export function blackButton(client) {
  return el("button.btn.black-button", {
    type: "button", text: "Black",
    title: "Cut the programme to black at once",
    onclick: () => client && client.call("program.take", { source: "" }).catch((e) => errorToast(e, "Cut to black")),
  });
}
