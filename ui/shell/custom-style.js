// The operator's own stylesheet: Settings > Simple > Your own stylesheet.
//
// Kept on the mixer with `ui.style.set`, so every page on this install gets
// it, and served at /custom.css, which theme.js links after the theme. Apply
// and Reset take effect on this page at once.

import { el, on } from "./dom.js";
import { applyCustomStyle } from "./theme.js";
import { toast } from "./toast.js";

const EXAMPLE = ":root {\n  --accent: #e0a020;\n  --bg: #101418;\n}";

/** The field in the Settings dialog. */
export function customStyleField(client) {
  const area = el("textarea", { rows: 8, style: { fontFamily: "var(--num)" }, spellcheck: false, placeholder: EXAMPLE, "aria-label": "Your own stylesheet" });
  const status = el("span.hint", { text: "Loading what the mixer keeps." });
  const file = el("input", { type: "file", accept: ".css,text/css", hidden: true });
  const save = async (css) => {
    try {
      const style = await client.call("ui.style.set", { css });
      area.value = style.css || "";
      show(status, style);
      applyCustomStyle(style.version);
      toast({ text: css ? "Your stylesheet is on, for every page of this mixer." : "Your stylesheet is off. The theme is as it was." });
    } catch (e) {
      toast({ kind: "error", text: (e && e.message) || String(e) });
    }
  };
  on(file, "change", async () => {
    const f = file.files && file.files[0];
    if (f) area.value = await f.text();
    file.value = "";
  });
  client
    .call("ui.style.get", {})
    .then((style) => {
      area.value = style.css || "";
      show(status, style);
    })
    .catch((e) => (status.textContent = (e && e.message) || String(e)));
  const buttons = el("div.row", {}, [
    el("button.btn.primary", { type: "button", text: "Apply", onclick: () => save(area.value) }),
    el("button.btn", { type: "button", text: "Load a file", onclick: () => file.click() }),
    el("button.btn", { type: "button", text: "Reset", onclick: () => save("") }),
    file,
  ]);
  return el("details.field", {}, [
    el("summary", { text: "Your own stylesheet" }),
    el("span.hint", { text: "CSS applied after the theme on every page of this mixer. Override the theme's variables, such as --accent, --bg and --text, or add rules. Needs an admin token." }),
    area,
    buttons,
    status,
  ]);
}

function show(status, style) {
  const kb = (n) => `${Math.ceil(n / 1024)} KiB`;
  status.textContent = style.bytes ? `${kb(style.bytes)} of ${kb(style.max_bytes)}.` : `None set. Up to ${kb(style.max_bytes)}.`;
}
