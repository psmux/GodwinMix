// Guests. Only this loads with the page; the panel loads when first shown.
import { lazyPanel } from "../../shell/lazy-panel.js";
lazyPanel({ id: "core/guests", title: "Guests", tag: "gmx-guests" }, () => import("./panel.js"));
