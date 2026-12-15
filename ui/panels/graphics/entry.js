// Graphics. Only this loads with the page; the gallery loads with its tab,
// the first time it is shown, and asks the mixer for nothing before then.
import { lazyView } from "../../shell/lazy-panel.js";
lazyView({ id: "core/graphics", title: "Graphics", slots: ["footer"], tag: "gmx-graphics" }, "gmx-graphics-view", () => import("./panel.js"));
