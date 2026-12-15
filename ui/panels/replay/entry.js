// Replay: the element, and the I, O and P keys, which fetch the panel first.
import { registerAll } from "../../shell/commands.js";
import { lazyPanel } from "../../shell/lazy-panel.js";
const load = () => import("./panel.js");
registerAll([["mark-in", "mark in", "markIn"], ["mark-out", "mark out", "markOut"], ["play-last", "play the last event", "playLast"]]
  .map(([id, what, f]) => ({ id: "replay." + id, title: "Replay: " + what, group: "Replay", run: () => load().then((m) => m[f]()) })));
lazyPanel({ id: "core/replay", title: "Replay", tag: "gmx-replay" }, load);
