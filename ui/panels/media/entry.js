// Media. Only this loads with the page; the panel and its library load with
// its tab, the first time it is shown.
import { lazyView } from "../../shell/lazy-panel.js";
lazyView({ id: "core/media", title: "Media", slots: ["footer"], tag: "gmx-media" }, "gmx-media-view", () => import("./panel.js"));
