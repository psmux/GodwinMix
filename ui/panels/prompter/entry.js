// Prompter. Only this loads with the page; the panel loads when first shown.
import { lazyPanel } from "../../shell/lazy-panel.js";
lazyPanel({ id: "core/prompter", title: "Prompter", tag: "gmx-prompter" }, () => import("./panel.js"));
