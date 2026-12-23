import { recordingState } from "../panels/outputs/recording.js";
import { sourceFileTests } from "./source-files.js";
import { mixerSettingsTests } from "./mixer-settings.js";
import { styleLinkTests } from "./style-links.js";
import { errorActionTests } from "./error-actions.js";
import { sourceChooserTests } from "./source-chooser.js";
import { textSourceTests } from "./text-sources.js";
import { liveDataTests } from "./live-data.js";
import { graphicTests } from "./graphics.js";
import { galleryTests } from "./gallery.js";
import { pluginGalleryTests } from "./plugins.js";
import { storeTests } from "./store.js";
import { mediaTests } from "./media.js";
import { studioTests } from "./studio.js";
import { programmeOutputTests } from "./programme-output.js";
import { monitorPaintTests } from "./monitor-paint.js";
import { transitionTests } from "./transitions.js";
import { studioNextTests } from "./studio-next.js";
import { sceneFixTests, sceneFixLoadTests } from "./scene-fix.js";
import { scenePictureTests } from "./scene-pictures.js";
import { greenScreenTests } from "./green-screen.js";
import { dockTests } from "./dock.js";
import { dockPanelTests } from "./dock-panels.js";
import { welcomeStepTests } from "./welcome.js";
import { channelTests } from "./channels.js";
import { liveboxTests } from "./channels-livebox.js";
import { watchWayTests } from "./watch-ways.js";
import { renditionTests } from "./renditions.js";
import { menubarTests } from "./menubar.js";
import { touchTests } from "./touch.js";
import { pageInteractTests } from "./page-interact.js";
import { phoneTests } from "./phone.js";
import { phoneReachTests } from "./phone-reach.js";
import { phoneHandsTests } from "./phone-hands.js";
import { channelRowsTests } from "./channels-rows.js";
import { installTests } from "./install.js";
import { showTests } from "./shows.js";
import { wallTests } from "./wall.js";
import { wallChannelTests } from "./wall-channels.js";
import { flowmapTests } from "./flowmap.js";
import { cameraTests } from "./cameras.js";
import { browserDeviceTests } from "./browser-devices.js";
import { presenceTests } from "./presence.js";
import { lanDeviceTests } from "./lan-devices.js";
import { agentsTests } from "./agents.js";
import { signInTests } from "./signin.js";
import { usersTests } from "./users.js";
import { tileLevelTests } from "./tile-levels.js";
import { recordingStopTests } from "./recording-stop.js";
import { runningTests } from "./running.js";
import { sourceBackupTests } from "./source-backup.js";
import { sourceBackupFormTests } from "./source-backup-form.js";
import { headendAdvancedTests } from "./headend-advanced.js";
import { outputsEditTests } from "./outputs-edit.js";
import { headendStationTests } from "./headend-station.js";
import { headendSetupTests } from "./headend-setup.js";
import { headendPictureTests } from "./headend-picture.js";
// The test runner: forty lines, no dependencies, no toolchain. Open the page,
// read the console, or read the list. Everything testable without a mixer is
// here, including the legacy adapter against a stubbed server.

import { Selection, overlaps, rectFrom } from "../shell/selection.js";
import { dbToPos, FLOOR, addView, dropView, meterClient } from "../shell/meter.js";
import { posToGain, gainToPos, gainLabel, UNITY, AudioGestures, ScrubGestures, audioFor } from "../shell/fader.js";
import {
  parseFrame,
  sheetWidthFor,
  pictureWidthFor,
  HEADER_BYTES,
  PREVIEW_STREAM,
  SheetPainter,
  PicturePainter,
} from "../client/frames.js";
import { Store, programLabel } from "../client/store.js";
import { programmeFeedWidth } from "../panels/multiview/programme-picture.js";
import { SchemaForm } from "../client/schema-form.js";
import { Client } from "../client/index.js";
import { RpcError, CODES } from "../client/errors.js";
import { rank, paramsSchema, methodForm } from "../shell/palette.js";
import { chordOf, DEFAULT_MAP } from "../shell/keymap.js";
import { IS_MAC } from "../shell/dom.js";
import { kindOfUri } from "../client/kinds.js";
import { PLATFORMS, platformOfHost, joinKey } from "../client/destinations.js";
import { schemaFor, paramsFor, schemeError } from "../panels/outputs/destination.js";
import { stateLabel, dotClass, stalledAdvice, ADVICE_AFTER } from "../panels/outputs/panel.js";
import { followStart } from "../panels/outputs/failure.js";
import { destinationsPill } from "../panels/header/destinations.js";
import { tagFor } from "../shell/registry.js";
import * as layout from "../shell/layout.js";
import { ART } from "../panels/welcome/tiles.js";
import { WelcomePanel, showWelcomeAgain } from "../panels/welcome/panel.js";
import { mosaicWanted } from "../panels/multiview/wanted.js";
import { connect } from "../client/index.js";
import { shell, panelSection } from "../shell/shell.js";
import { buildTile, syncTile } from "../panels/sources/tile.js";
import { repeatRequest } from "../panels/sources/clip-end.js";
import { withParams } from "../client/kind-params.js";
import { settableOnly, setRequest } from "../panels/sources/setreq.js";
import { SceneMirror } from "../kits/protocol/mirror.js";
import { Prediction, mergeProps } from "../kits/protocol/predict.js";
import { gizmosFor, handlesFor, applyDrag } from "../kits/canvas/gizmos.js";
import { snapTargets, snapDelta } from "../kits/canvas/snap.js";
import { safeAreas } from "../kits/canvas/safe.js";
import { describeForm, valuesOf, readForm, missing } from "../kits/schema/describe.js";
import { layoutFor, applyRules, controlsOf } from "../kits/schema/ui-schema.js";

let passed = 0;
let failed = 0;
const out = document.getElementById("out");

function test(name, fn) {
  try {
    fn();
    passed += 1;
    line("ok", name);
  } catch (e) {
    failed += 1;
    line("fail", `${name}: ${e.message}`);
    console.error(name, e);
  }
}

function line(kind, text) {
  const row = document.createElement("div");
  row.className = "row sm";
  row.innerHTML = `<span class="dot ${kind === "ok" ? "live" : "failed"}"></span>`;
  row.appendChild(document.createTextNode(`${kind === "ok" ? "ok  " : "FAIL"}  ${text}`));
  if (out) out.appendChild(row);
  console[kind === "ok" ? "log" : "error"](`${kind === "ok" ? "PASS" : "FAIL"}  ${text}`);
}

function eq(a, b, what) {
  const x = JSON.stringify(a);
  const y = JSON.stringify(b);
  if (x !== y) throw new Error(`${what || "value"}: expected ${y}, got ${x}`);
}

function ok(v, what) {
  if (!v) throw new Error(what || "expected something truthy");
}

function near(a, b, tol, what) {
  if (Math.abs(a - b) > tol) throw new Error(`${what || "value"}: ${a} is not within ${tol} of ${b}`);
}

dockTests(test, eq, ok);
presenceTests(test, eq, ok);

// ---------------------------------------------------------------- selection

const ORDER = ["a", "b", "c", "d", "e"];

test("a scene read again after a restart takes the restarted core's patches", () => {
  const mirror = new SceneMirror({});
  const scene = (id, name) => ({ id, kind: "scene", name, parent: null });
  ok(mirror.applyPatch({ seq: 40, added: [scene("one", "One")] }).applied, "the first patch");
  // The core restarted: the page reads the document again, and the patches
  // that follow are numbered from one.
  mirror.reset([]);
  const after = mirror.applyPatch({ seq: 1, added: [scene("grey", "Grey")] });
  ok(after.applied, "patch 1 after the restart was dropped as a duplicate of 40");
  ok(mirror.record("grey"), "the scene made after the restart is in the mirror");
});

test("a plain click replaces the selection", () => {
  const s = new Selection();
  s.click("b", ORDER, {});
  s.click("d", ORDER, {});
  eq(s.list(ORDER), ["d"]);
  eq(s.anchor, "d");
});

test("Ctrl click toggles one and moves the anchor", () => {
  const s = new Selection();
  s.click("b", ORDER, {});
  s.click("d", ORDER, { toggle: true });
  eq(s.list(ORDER), ["b", "d"]);
  eq(s.anchor, "d");
  s.click("b", ORDER, { toggle: true });
  eq(s.list(ORDER), ["d"]);
});

test("Shift click extends from the anchor in display order, both ways", () => {
  const s = new Selection();
  s.click("d", ORDER, {});
  s.click("b", ORDER, { extend: true });
  eq(s.list(ORDER), ["b", "c", "d"]);
  // The anchor stays put, so a second Shift click regrows rather than restarts.
  eq(s.anchor, "d");
  s.click("e", ORDER, { extend: true });
  eq(s.list(ORDER), ["d", "e"]);
});

test("pressing inside a multiple selection keeps it until release", () => {
  const s = new Selection();
  s.set(["a", "b", "c"], "a");
  const deferred = s.press("b", ORDER, {});
  eq(s.list(ORDER), ["a", "b", "c"], "the selection survives the press");
  ok(deferred, "release has something to do");
  s.release(deferred);
  eq(s.list(ORDER), ["b"], "a click with no drag collapses to the one pressed");
});

test("pressing outside the selection selects that one immediately", () => {
  const s = new Selection();
  s.set(["a"], "a");
  const deferred = s.press("c", ORDER, {});
  eq(deferred, null);
  eq(s.list(ORDER), ["c"]);
});

test("a sweep replaces, and Ctrl held adds to what was there", () => {
  const s = new Selection();
  s.marquee(["a", "b"], false, []);
  eq(s.list(ORDER), ["a", "b"]);
  s.marquee(["d"], true, ["a", "b"]);
  eq(s.list(ORDER), ["a", "b", "d"]);
});

test("Ctrl+A takes everything and Escape clears it", () => {
  const s = new Selection();
  s.selectAll(ORDER);
  eq(s.list(ORDER), ORDER);
  s.clear();
  eq(s.size, 0);
});

test("rectangles overlap by touching, and a sweep normalises its corners", () => {
  ok(overlaps({ x: 0, y: 0, w: 10, h: 10 }, { x: 9, y: 9, w: 5, h: 5 }));
  ok(!overlaps({ x: 0, y: 0, w: 10, h: 10 }, { x: 11, y: 0, w: 5, h: 5 }));
  eq(rectFrom(30, 40, 10, 20), { x: 10, y: 20, w: 20, h: 20 });
});

// ---------------------------------------------------------------- meters

test("the meter scale gives the working range most of the travel", () => {
  eq(dbToPos(0), 1);
  eq(dbToPos(-70), 0);
  eq(dbToPos(FLOOR), 0);
  near(dbToPos(-20), 0.35, 0.001, "-20 dBFS");
  ok(dbToPos(-20) > 0.3 && dbToPos(-20) < 0.4, "-20 dBFS is about a third up");
  ok(dbToPos(-6) > dbToPos(-12), "louder is higher");
});

test("recording startup is shown as preparing rather than a failure", () => {
  eq(recordingState({ state: "connecting" }), { label: "Preparing recording", dot: "connecting" });
  eq(recordingState({ state: "live" }).label, "Recording");
  eq(recordingState({ state: "failed" }).dot, "failed");
});

test("releasing an unchanged fader unblocks shared panel rendering", () => {
  const audio = new AudioGestures({ call: () => Promise.resolve({}) });
  const input = document.createElement("input");
  input.type = "range";
  audio.bindFader(input, "cam-wide", "gain");
  input.dispatchEvent(new PointerEvent("pointerdown", { detail: 1 }));
  ok(audio.busy);
  let rendered = false;
  audio.defer(() => { rendered = true; });
  input.dispatchEvent(new PointerEvent("pointerup"));
  ok(!audio.busy);
  ok(rendered);
});

// ---------------------------------------------------------------- faders

test("the fader is a straight line in dB with unity at three quarters", () => {
  near(posToGain(UNITY), 1, 0.0001, "unity");
  near(gainToPos(1), UNITY, 0.0001, "unity back again");
  eq(posToGain(0), 0);
  near(posToGain(1), 10, 0.01, "the top of the fader is the mixer's ceiling");
});

test("a gain round trips through the curve", () => {
  for (const gain of [0.05, 0.25, 0.5, 1, 2, 4, 9.9]) {
    near(posToGain(gainToPos(gain)), gain, gain * 0.02, `gain ${gain}`);
  }
});

test("the gain label reads the way an operator expects", () => {
  eq(gainLabel(0), "off");
  eq(gainLabel(1), "0.0");
  eq(gainLabel(2)[0], "+");
  ok(gainLabel(0.5).startsWith("-"));
});

test("audio controls and seeking send the API source id", () => {
  const calls = [];
  const client = { call: (method, params) => { calls.push({ method, params }); return Promise.resolve({}); } };
  const audio = new AudioGestures(client);
  audio.setMuted("cam1", true);
  audio._post("cam1", "gain", UNITY);
  const scrub = new ScrubGestures(client);
  scrub._post("cam1", 500);
  eq(calls.map((call) => call.params.id), ["cam1", "cam1", "cam1"]);
  ok(calls.every((call) => !("source" in call.params)));
});

test("audio panels share one gesture state and display local gain in gain units", () => {
  const client = { call: async () => ({}) };
  const audio = audioFor(client);
  eq(audio === audioFor(client), true);
  audio.active.add("camera/gain");
  eq(audio.shown("camera/gain", 1), 1);
  audio.local.set("camera/gain", UNITY);
  eq(audio.shown("camera/gain", 0.5), 1);
});

test("saved layouts keep control panels outside the monitor", () => {
  const old = { main: ["core/program", "core/sources"], footer: ["core/outputs", "core/media"] };
  const migrated = layout.place(old, "main", "core/scenes");
  eq(migrated.monitor, ["core/program"]);
  ok(!migrated.main.includes("core/program"));
  ok(migrated.main.includes("core/outputs") && migrated.main.includes("core/media"));
  // And the scenes lead the sources, whatever order the saved layout had.
  eq(layout.place({ main: ["core/sources", "core/scenes"] }, "sidebar", "ndi/senders").main, ["core/scenes", "core/sources"]);
});

test("the mute button toggles the latest source state", () => {
  const muted = [];
  const source = { id: "cam1", uri: "test://smpte", muted: false, gain: 1 };
  const tile = buildTile(source, { audio: { bindFader() {} }, scrub: {}, onMute: (id, value) => muted.push(value) });
  syncTile(tile, source, {});
  tile.mute.click();
  syncTile(tile, { ...source, muted: true }, {});
  tile.mute.click();
  eq(muted, [true, false]);
});

test("a source with no audio says why its mute and fader are dead", () => {
  // A disabled button with "Mute" on it and nothing else reads as broken.
  const source = { id: "slide", uri: "file:///deck.png", has_audio: false, gain: 1 };
  const tile = buildTile(source, { audio: { bindFader() {} }, scrub: {}, onMute: () => {} });
  syncTile(tile, source, {});
  ok(tile.mute.disabled, "a source with no audio cannot be muted");
  eq(tile.mute.title, "This source has no audio");
  eq(tile.fader.title, "This source has no audio");
  // One that does have audio keeps the words it always had.
  const heard = { id: "cam1", uri: "test://smpte", muted: false, gain: 1 };
  const other = buildTile(heard, { audio: { bindFader() {} }, scrub: {}, onMute: () => {} });
  syncTile(other, heard, {});
  eq(other.mute.title, "Mute");
});

test("a clip held at its end says so on its tile, and says Clip again once it plays", () => {
  const clip = { id: "intro", uri: "file:///intro.mp4", seekable: true, gain: 1, at_end: "hold" };
  const tile = buildTile(clip, { audio: { bindFader() {} }, scrub: { bind() {} }, onMute: () => {} });
  syncTile(tile, clip, {});
  eq(tile.playback.textContent, "Clip");
  syncTile(tile, { ...clip, ended: true }, {});
  eq(tile.playback.textContent, "Clip, ended");
  syncTile(tile, clip, {});
  eq(tile.playback.textContent, "Clip");
});

test("Repeat on a clip's tile follows the clip and asks for the other word when pressed", () => {
  const asked = [];
  const clip = { id: "opener", uri: "file:///opener.mp4", seekable: true, gain: 1, at_end: "leave" };
  const deps = { audio: { bindFader() {} }, scrub: { bind() {} }, onMute: () => {}, onRepeat: (s, on) => asked.push(repeatRequest(s, on)) };
  const tile = buildTile(clip, deps);
  syncTile(tile, clip, {});
  ok(!tile.repeat.hidden, "a clip that says what it does at its end shows the toggle");
  eq(tile.repeat.getAttribute("aria-pressed"), "false");
  tile.repeat.click();
  eq(asked[0], { id: "opener", params: { at_end: "repeat" } });
  syncTile(tile, { ...clip, at_end: "repeat" }, {});
  eq(tile.repeat.getAttribute("aria-pressed"), "true");
  ok(tile.repeat.classList.contains("on"));
  // Off again goes back to leaving the scene, which is what it was set to.
  tile.repeat.click();
  eq(asked[1], { id: "opener", params: { at_end: "leave" } });
  // A clip that never said otherwise goes back to holding its last frame.
  eq(repeatRequest({ id: "other", at_end: "repeat" }, false), { id: "other", params: { at_end: "hold" } });
  // A core that does not say at_end gets no toggle, rather than one that lies.
  const old = buildTile({ ...clip, id: "old", at_end: undefined }, deps);
  syncTile(old, { ...clip, id: "old", at_end: undefined }, {});
  ok(old.repeat.hidden);
});

test("a built in kind's published params join its settings form, the drawable ones only", () => {
  const page = { type: "object", properties: { name: { type: "string", title: "Name" } } };
  const core = {
    properties: {
      at_end: { type: "string", enum: ["repeat", "hold", "leave"], default: "hold" },
      alpha: { anyOf: [{ type: "boolean" }, { const: "auto" }] },
      name: { type: "string", title: "Something else" },
    },
  };
  const merged = withParams(page, core);
  eq(Object.keys(merged.properties), ["name", "at_end"]);
  eq(merged.properties.name.title, "Name", "the page's own box is kept");
  eq(withParams(page, null).properties, page.properties);
});

test("control sections collapse without destroying their panels", () => {
  const panel = document.createElement("div");
  const section = panelSection("core/sources", panel);
  eq(section.tagName, "DETAILS");
  eq(section.querySelector("summary").textContent, "Sources");
  section.open = false;
  ok(section.contains(panel));
  section.open = true;
  ok(section.contains(panel));
});

// ---------------------------------------------------------------- frames

test("a frame header is sixteen little endian bytes then JPEG", () => {
  const buf = new ArrayBuffer(HEADER_BYTES + 3);
  const view = new DataView(buf);
  view.setUint32(0, 4821, true);
  view.setUint32(4, 7, true);
  view.setBigUint64(8, 1234567890n, true);
  new Uint8Array(buf).set([0xff, 0xd8, 0xff], HEADER_BYTES);
  const frame = parseFrame(buf);
  eq(frame.seq, 4821);
  eq(frame.layout, 7);
  ok(frame.runningTimeMs === 1234567890n);
  eq([...frame.jpeg], [0xff, 0xd8, 0xff]);
});

test("a frame shorter than its header is refused rather than misread", () => {
  eq(parseFrame(new ArrayBuffer(8)), null);
});

test("the sheet width asked for is the tile's real pixels, never more", () => {
  // Four tiles across at 168 CSS pixels on a plain screen: 168*4 = 672, up to 672.
  eq(sheetWidthFor(168, 4, 1), 672);
  // The same on a retina screen is twice that.
  eq(sheetWidthFor(168, 4, 2), 1344);
  // Never below the floor or above the ceiling the protocol allows.
  eq(sheetWidthFor(40, 1, 1), 320);
  eq(sheetWidthFor(1000, 4, 2), 2560);
});

test("a monitor picture is asked for at its device pixels, up to 1080p", () => {
  eq(pictureWidthFor(700, 1), 700);
  eq(pictureWidthFor(700, 2), 1400);
  eq(pictureWidthFor(1300, 2), 1920);
  eq(pictureWidthFor(100, 1), 320);
  eq(pictureWidthFor(801, 1) % 2, 0);
});

test("the Programme monitor reads the programme feed only when its cell is too small", () => {
  eq(programmeFeedWidth(1400, 1920, 2), 1400);
  eq(programmeFeedWidth(900, 1920, 2), 0);
  eq(programmeFeedWidth(1400, 0, 0), 0);
  eq(programmeFeedWidth(2400, 2560, 3), 1920);
});

test("reattaching a visible canvas restores the latest picture immediately", () => {
  const painter = new SheetPainter();
  const bitmap = document.createElement("canvas");
  bitmap.width = 2; bitmap.height = 2;
  const brush = bitmap.getContext("2d");
  brush.fillStyle = "#ff0000"; brush.fillRect(0, 0, 2, 2);
  painter.bitmap = bitmap;
  painter.setLayout({ cells: [{ index: 0, x: 0, y: 0, w: 2, h: 2 }] });
  const target = document.createElement("canvas");
  target.width = 2; target.height = 2;
  const detach = painter.attach(target, 0);
  eq([...target.getContext("2d").getImageData(0, 0, 1, 1).data], [255, 0, 0, 255]);
  detach(); painter.destroy();
});

test("attaching one canvas leaves the others as they are", () => {
  // The Sources panel attaches every tile again on each render. Each attach
  // used to repaint every canvas, the programme monitor included, dozens of
  // times a second, and the page read its frames late for it.
  const painter = new SheetPainter();
  const bitmap = document.createElement("canvas");
  bitmap.width = 2; bitmap.height = 2;
  const brush = bitmap.getContext("2d");
  brush.fillStyle = "#ff0000"; brush.fillRect(0, 0, 2, 2);
  painter.bitmap = bitmap;
  painter.setLayout({ cells: [{ index: 0, x: 0, y: 0, w: 2, h: 2 }] });
  const monitor = document.createElement("canvas");
  monitor.width = 2; monitor.height = 2;
  painter.attach(monitor, 0);
  const mark = monitor.getContext("2d");
  mark.fillStyle = "#0000ff"; mark.fillRect(0, 0, 2, 2);
  const tile = document.createElement("canvas");
  tile.width = 2; tile.height = 2;
  painter.attach(tile, 0);
  eq([...tile.getContext("2d").getImageData(0, 0, 1, 1).data], [255, 0, 0, 255]);
  eq([...mark.getImageData(0, 0, 1, 1).data], [0, 0, 255, 255], "the monitor was painted again");
  painter.destroy();
});

test("a snapshot restores the frame layout without a separate layout event", () => {
  const client = new Client({ name: "test" }, new Store());
  const multiview = { width: 640, height: 360, cells: [{ index: 0, x: 0, y: 0, w: 640, h: 360 }] };
  client.handleEvent("snapshot", { state: { multiview }, seq: 1 });
  eq(client.sheet.layout, multiview);
});

// ---------------------------------------------------------------- store

test("the store renders at flush and not before", () => {
  const store = new Store();
  let renders = 0;
  store.subscribe(() => {
    renders += 1;
  });
  store.snapshot({ program: "cam1", sources: [{ id: "cam1", name: "Cam 1" }] }, 10);
  store.patchSource("cam1", { state: "live" });
  store.patch({ uptime_secs: 5 });
  eq(renders, 0, "nothing painted yet");
  store.flush();
  eq(renders, 1, "one paint for the whole batch");
  store.flush();
  eq(renders, 1, "a flush with nothing dirty paints nothing");
});

test("the store answers tally from programme and preview", () => {
  const store = new Store();
  store.snapshot({ program: "cam1", preview: "cam2", sources: [] }, 1);
  eq(store.tallyOf("cam1"), "program");
  eq(store.tallyOf("cam2"), "preview");
  eq(store.tallyOf("cam3"), "off");
});

test("a live scene survives the snapshot a reconnect brings", () => {
  // The core reports a multi item scene as `scene`, with `program` null,
  // because there is no single source to name. The take event used to be
  // folded into `program`, so the two disagreed and any reconnect under a
  // live scene left the desk reading "black" while it was on air.
  const store = new Store();
  store.patch({ program: null, scene: "Two box" });
  eq(store.state.scene, "Two box");
  store.snapshot({ program: null, scene: "Two box", sources: [] }, 1);
  eq(store.state.scene, "Two box", "the snapshot still knows what is on air");
  eq(store.state.program, null, "and does not invent a source for it");

  // A single source take still names the source, which is what tally reads.
  store.snapshot({ program: "cam1", scene: null, sources: [] }, 2);
  eq(store.tallyOf("cam1"), "program");
});

test("what is on air is named once, for every bar that shows it", () => {
  const sources = [{ id: "cam1", name: "Camera 1" }];
  eq(programLabel({ program: null, scene: null, sources }), null, "nothing on air");
  eq(programLabel({ program: "cam1", scene: null, sources }), "Camera 1", "a single source by its name");
  eq(programLabel({ program: "gone", scene: null, sources }), "gone", "a source this page has not heard of");
  eq(programLabel({ program: null, scene: "Two box", sources }), "Two box", "a scene, before anybody renames it");
  // The header and the programme monitor both read this, and both kept the
  // old name after a rename because the core never revises what it said.
  eq(programLabel({ program: null, scene: "Scene 3", sceneName: "tb-one", sources }), "tb-one", "the name it goes by now");
  // A one item scene sends both. The header said "Camera 1" over Scene 2.
  eq(programLabel({ program: "cam1", scene: "Scene 2", sources }), "Scene 2", "a one item scene by the scene's name");
});

test("the name a renamed scene goes by survives the snapshot too", () => {
  // The status document has no field for it: the core reports the scene on air
  // by the name it had when it was taken, and the scene session works out what
  // it is called now. A re-subscribe brings a snapshot, and wiping the answer
  // there put the old name back in the header a moment after the rename.
  const store = new Store();
  store.patch({ scene: "Scene 3", sceneName: "tb-one" });
  store.snapshot({ program: null, scene: "Scene 3", sources: [] }, 1);
  eq(store.state.sceneName, "tb-one", "the snapshot took the current name away");
  eq(store.state.scene, "Scene 3", "and the core still says the old one");
});

test("meters do not dirty the store, because they arrive ten times a second", () => {
  const store = new Store();
  store.flush(true);
  let renders = 0;
  store.subscribe(() => {
    renders += 1;
  });
  store.setMeters([-12, -14], { cam1: [-20] });
  store.flush();
  eq(renders, 0);
  eq(store.state.meters.sources.cam1, [-20]);
});

// ---------------------------------------------------------------- ext union

test("the widest width and the highest rate win, and a release gives it back", () => {
  const client = new Client({ name: "test", subscribe: () => Promise.resolve({}) }, new Store());
  const small = client.want("multiview", { fps: 4, width: 640 });
  const big = client.want("multiview", { fps: 8, width: 1280 });
  eq(client.extSpec(), { multiview: { fps: 8, width: 1280 } });
  big.release();
  eq(client.extSpec(), { multiview: { fps: 4, width: 640 } });
  small.release();
  eq(client.extSpec(), {}, "nothing wanted means nothing subscribed");
});

test("a boolean ext stays a boolean", () => {
  const client = new Client({ name: "test", subscribe: () => Promise.resolve({}) }, new Store());
  const want = client.want("meters");
  eq(client.extSpec(), { meters: true });
  want.release();
  eq(client.extSpec(), {});
});

test("a meter drawn on the page is what asks the core for levels", () => {
  // `ext.meters` alone governs `event/meters`, whatever a client lists among
  // its event patterns. Every meter in this UI therefore sat empty against a
  // source making a sound, because nothing ever asked. The ask belongs to the
  // meters themselves: the first one drawn takes it, the last one to go gives
  // it back, and a page with none costs the core nothing.
  const client = new Client({ name: "test", subscribe: () => Promise.resolve({}) }, new Store());
  meterClient(client);
  eq(client.extSpec(), {}, "levels were asked for before anything drew them");
  addView("test:master", "program", document.createElement("div"), "h");
  eq(client.extSpec(), { meters: true }, "a meter is on screen and nothing asked for levels");
  addView("test:cam1", "src:cam1", document.createElement("div"), "v");
  dropView("test:master");
  eq(client.extSpec(), { meters: true }, "the ask went back while a meter was still drawn");
  dropView("test:cam1");
  eq(client.extSpec(), {}, "the last meter went and the core is still measuring");
  meterClient(null);
});

// ---------------------------------------------------------------- errors

test("an error names its next step and says whether a retry is honest", () => {
  const err = new RpcError(CODES.SAFETY, "held by min_hold_ms. Wait 3.2 seconds and take again.", { retry_after_ms: 3200 });
  eq(err.retryable, true);
  eq(err.retryAfterMs, 3200);
  eq(err.nextStep, "Wait 3.2 seconds and take again.");
  ok(err.title.length > 0);
});

test("a not found is not retryable", () => {
  eq(new RpcError(CODES.NOT_FOUND, "no such source cam9.", {}).retryable, false);
});

// ---------------------------------------------------------------- schema

test("a schema becomes controls, and reading gives back what was typed", () => {
  const form = new SchemaForm(
    {
      type: "object",
      required: ["uri"],
      properties: {
        uri: { type: "string", title: "Address" },
        fps: { type: "integer", default: 30 },
        loop: { type: "boolean", default: true },
        secret: { type: "string", format: "secret" },
      },
    },
    { uri: "rtmp://x/y", secret: "already set" }
  );
  const values = form.read();
  eq(values.uri, "rtmp://x/y");
  eq(values.fps, 30);
  eq(values.loop, true);
  eq(values.secret, undefined, "an untouched secret is left out rather than blanked");
  eq(form.missing(), []);
});

test("a missing required field is named", () => {
  const form = new SchemaForm({ type: "object", required: ["uri"], properties: { uri: { type: "string" } } }, {});
  eq(form.missing(), ["uri"]);
  eq(form.validate(), false);
});

test("if and then hide the fields that do not apply", () => {
  // `if`/`then` decides what is shown, not what exists: every field is
  // declared in `properties` and the condition makes it appear. A property
  // that lives only inside a `then` block has no control in any of the three
  // readers (browser, TypeScript, Python), which is what `x-gmx-group` and a
  // plugin's own editor are for. `client/kinds.js` writes the page kind this
  // way, and so does every schema that ships.
  const form = new SchemaForm(
    {
      type: "object",
      properties: {
        kind: { type: "string", enum: ["file", "page"], default: "file" },
        superimpose: { type: "string", enum: ["off", "auto"], default: "off" },
      },
      allOf: [
        {
          if: { properties: { kind: { const: "page" } } },
          then: { properties: { superimpose: {} } },
        },
      ],
    },
    {}
  );
  eq(form.read().superimpose, undefined, "hidden while the kind is file");
  const select = form.el.querySelector("select");
  select.value = "page";
  select.dispatchEvent(new Event("change"));
  eq(form.read().superimpose, "off", "shown once the kind is page");
});

test("a unit annotation is printed beside the control", () => {
  const form = new SchemaForm({ type: "object", properties: { queue: { type: "number", "x-gmx-unit": "s" } } }, {});
  ok(form.el.querySelector(".unit"), "the unit is on screen");
  eq(form.el.querySelector(".unit").textContent, "s");
});

// ---------------------------------------------------------------- outputs

test("a platform is recognised from the masked host the core hands out", () => {
  eq(platformOfHost("rtmp://a.rtmp.youtube.com/\u2026").id, "youtube");
  eq(platformOfHost("rtmps://live-api-s.facebook.com/\u2026").id, "facebook");
  eq(platformOfHost("rtmp://live.twitch.tv/\u2026").id, "twitch");
  // A Twitch regional ingest, which is not the default one on the table.
  eq(platformOfHost("rtmp://lhr03.contribute.live-video.net/\u2026").id, "twitch");
  // Anything else falls back to something the form can still open with.
  eq(platformOfHost("rtmp://rtmp.church.example/\u2026").id, "custom");
  eq(platformOfHost("srt://192.168.1.50/\u2026").id, "srt");
  eq(platformOfHost("").id, "custom");
});

test("a stream key pasted with whitespace round it is trimmed onto the server", () => {
  eq(joinKey("rtmp://a.rtmp.youtube.com/live2", "  abcd-efgh-ijkl \n"), "rtmp://a.rtmp.youtube.com/live2/abcd-efgh-ijkl");
  // A trailing slash on the server must not double up.
  eq(joinKey("rtmp://a.rtmp.youtube.com/live2/", "abcd"), "rtmp://a.rtmp.youtube.com/live2/abcd");
  // No key is a server on its own, not a trailing slash.
  eq(joinKey("srt://192.168.1.50:9000", ""), "srt://192.168.1.50:9000");
});

test("adding a destination asks for the key and builds the whole address", () => {
  const yt = PLATFORMS.find((p) => p.id === "youtube");
  const form = new SchemaForm(schemaFor(yt, null), {});
  // The ingest is filled in and the id defaults to the platform, so a
  // volunteer has one box to touch.
  eq(form.read().id, "youtube");
  eq(form.read().server, "rtmp://a.rtmp.youtube.com/live2");
  eq(form.read().key, undefined, "an untyped secret is never sent");
  eq(form.missing(), ["key"], "the key is the one thing still wanted");

  const key = form.fields.find((f) => f.name === "key").input;
  eq(key.type, "password", "a stream key is never on screen in the clear");
  key.value = " abcd-efgh-ijkl ";
  key.dispatchEvent(new Event("input"));

  const asked = paramsFor(yt, null, form.read());
  eq(asked.error, undefined);
  eq(asked.params.uri, "rtmp://a.rtmp.youtube.com/live2/abcd-efgh-ijkl");
  eq(asked.params.id, "youtube");
  eq(asked.params.policy, "cdn", "a platform gets the backing off policy by default");
});

test("editing a destination sends no address unless the key was retyped", () => {
  const yt = PLATFORMS.find((p) => p.id === "youtube");
  const output = { id: "youtube", uri_host: "rtmp://a.rtmp.youtube.com/\u2026", state: "reconnecting", reconnects: 47, queue_secs: 0, has_key: false };
  const form = new SchemaForm(schemaFor(yt, output), {});
  eq(form.read().key, undefined, "the key field starts empty");
  eq(form.fields.find((f) => f.name === "key").input.placeholder, "kept");
  ok(!form.fields.find((f) => f.name === "id"), "the id is not editable here");

  // Only the buffer moved. Sending a uri here would need a key nobody has.
  const queue = form.fields.find((f) => f.name === "queue_secs").input;
  queue.value = "8";
  queue.dispatchEvent(new Event("input"));
  let asked = paramsFor(yt, output, form.read());
  eq(asked.params.uri, undefined, "an untouched key must not be rebuilt");
  eq(asked.params.queue_secs, 8);
  eq(asked.params.policy, undefined, "keep means keep");

  // Now the key, which rebuilds the whole address from the ingest on file.
  const key = form.fields.find((f) => f.name === "key").input;
  key.value = "wxyz-1234";
  key.dispatchEvent(new Event("input"));
  asked = paramsFor(yt, output, form.read());
  eq(asked.params.uri, "rtmp://a.rtmp.youtube.com/live2/wxyz-1234");
  eq(asked.params.id, "youtube");
});

test("a server changed on its own says what else it needs", () => {
  const twitch = PLATFORMS.find((p) => p.id === "twitch");
  const output = { id: "twitch", uri_host: "rtmp://live.twitch.tv/\u2026", state: "live", reconnects: 0, queue_secs: 1, has_key: true };
  // A regional ingest pasted over the default, with the key left alone. The
  // key is half the address and the core will not hand it back, so this has
  // to be refused out loud rather than half applied or silently dropped.
  const asked = paramsFor(twitch, output, { server: "rtmp://lhr03.contribute.live-video.net/app" });
  ok(asked.error, "a half address must not go through");
  ok(asked.error.includes("Replace key"), asked.error);
  eq(asked.params, undefined);
});

  test("a custom RTMP server takes a whole address with no key, on an add and on an edit", () => {
    const custom = PLATFORMS.find((x) => x.id === "custom");
    const add = paramsFor(custom, null, { id: "mine", server: "rtmp://127.0.0.1:1935/live/test2", key: "" });
    eq(add.params && add.params.uri, "rtmp://127.0.0.1:1935/live/test2");
    ok(!schemaFor(custom, null).required.includes("key"), "the form says the key may be blank, so it may");
    const split = paramsFor(custom, null, { id: "mine", server: "rtmp://127.0.0.1:1935/live", key: "test2" });
    eq(split.params.uri, "rtmp://127.0.0.1:1935/live/test2");
    const output = { id: "mine", uri_host: "rtmp://127.0.0.1:1935/…", has_key: true };
    const edit = paramsFor(custom, output, { server: "rtmp://127.0.0.1:1935/live/edited" });
    eq(edit.params && edit.params.uri, "rtmp://127.0.0.1:1935/live/edited");
    const untouched = paramsFor(custom, output, { queue_secs: 6 });
    ok(untouched.params && untouched.params.uri === undefined, "an edit that names no address keeps the one in force");
    // A platform with a published ingest still needs its key.
    const yt = PLATFORMS.find((x) => x.id === "youtube");
    ok(paramsFor(yt, null, { id: "yt", server: yt.server, key: "" }).error, "YouTube with no key is still refused");
  });

test("an address with no scheme is refused here, not by the core", () => {
  // What a tester typed: a host and a port, no rtmp:// in front. This used to
  // go to the core, which answered with a sentence about writing a `type`
  // field and a list of output kinds. The form has no `type` field.
  const custom = PLATFORMS.find((x) => x.id === "custom");
  const asked = paramsFor(custom, null, { id: "mine", server: "127.0.0.1:1935/live", key: "" });
  eq(asked.params, undefined, "half an address must not be sent");
  eq(asked.field, "server", "the refusal names the box to outline");
  ok(asked.error.includes("rtmp://127.0.0.1:1935/live"), asked.error);
  ok(!asked.error.includes("type"), "nothing about a field this form does not have");

  // A whole address still goes through, on both kinds.
  eq(schemeError(custom, "rtmp://127.0.0.1:1935/live/key"), null);
  eq(schemeError(custom, "rtmps://live-api-s.facebook.com:443/rtmp/x"), null);
  const srt = PLATFORMS.find((x) => x.id === "srt");
  eq(schemeError(srt, "srt://192.168.1.50:9000"), null);
  // And the wrong scheme for the tile is caught as well.
  ok(schemeError(srt, "rtmp://192.168.1.50:9000").includes("srt://"));
  ok(schemeError(custom, "http://example.org/live").includes("rtmp://"));
  // An edit that names no address is untouched by any of this.
  const output = { id: "mine", uri_host: "rtmp://127.0.0.1:1935/…", has_key: true };
  ok(paramsFor(custom, output, { queue_secs: 6 }).params, "an edit with no address is still allowed");
});

test("the two policies are named rather than spelled own and cdn", () => {
  // "When it drops" offering "own" and "cdn" and nothing else is two words
  // nobody outside this codebase has met.
  const custom = PLATFORMS.find((x) => x.id === "custom");
  const policy = schemaFor(custom, null).properties.policy;
  eq(policy.enum, ["own", "cdn"], "the values stay the protocol's");
  eq(policy["x-gmx-labels"].length, 2);
  ok(policy["x-gmx-labels"][0].toLowerCase().includes("quickly"), policy["x-gmx-labels"][0]);
  ok(policy["x-gmx-labels"][1].toLowerCase().includes("back off"), policy["x-gmx-labels"][1]);
  ok(policy.description.includes("own retries quickly"), policy.description);
  const editing = schemaFor(custom, { id: "mine", uri_host: "rtmp://h/…", has_key: true }).properties.policy;
  eq(editing.enum.length, editing["x-gmx-labels"].length, "every choice on an edit is named too");
});

test("a plugin's notice sits above its fields, and only a web link is a link", () => {
  const notice = { text: "NDI® is a registered trademark of Vizrt NDI AB.", link: "https://ndi.video/", label: "ndi.video" };
  const form = new SchemaForm({ type: "object", "x-gmx-notice": notice, properties: { name: { type: "string" } } }, {});
  const p = form.el.firstElementChild;
  ok(p.classList.contains("notice") && p.textContent.includes("Vizrt NDI AB"), p.outerHTML);
  eq(p.querySelector("a").getAttribute("href"), "https://ndi.video/");
  const bad = new SchemaForm({ type: "object", "x-gmx-notice": { text: "hi", link: "javascript:alert(1)" }, properties: {} }, {});
  ok(!bad.el.querySelector("a"), "a script link is dropped, the text kept");
  ok(!new SchemaForm({ type: "object", properties: {} }, {}).el.querySelector(".notice"));
});

test("an SRT destination has an address and no key at all", () => {
  const srt = PLATFORMS.find((p) => p.id === "srt");
  const form = new SchemaForm(schemaFor(srt, null), {});
  ok(!form.fields.find((f) => f.name === "key"), "there is no stream key in SRT");
  const server = form.fields.find((f) => f.name === "server").input;
  server.value = "srt://192.168.1.50:9000";
  server.dispatchEvent(new Event("input"));
  const asked = paramsFor(srt, null, form.read());
  eq(asked.params.uri, "srt://192.168.1.50:9000");
  eq(asked.params.policy, "own");
});

test("an output's row stands through a status, so a button held for a moment is still there", () => {
  // A click is a press and a release on one element. The panel used to make
  // every row again on each render, thirty times a second with a destination
  // reconnecting, and nothing a person pressed ever fired.
  const state = { outputs: [{ id: "primary", state: "reconnecting", reconnects: 1, queue_secs: 0, has_key: true, uri_host: "rtmp://h/\u2026" }] };
  const panel = document.createElement("gmx-outputs");
  panel.setClient({ state, onRender: () => () => {}, call: async () => ({}) });
  document.body.appendChild(panel);
  const edit = () => [...panel.querySelectorAll(".output-row button")].find((b) => b.textContent === "Edit");
  const before = edit();
  ok(before, "no Edit button was drawn");
  state.outputs = [Object.assign({}, state.outputs[0], { reconnects: 2, queue_secs: 1.5 })];
  panel.render(state);
  ok(edit() === before, "the Edit button was made again by a status that changed only numbers");
  ok(panel.textContent.includes("attempt 2"), "and the row still has to say the new number");
  state.outputs = state.outputs.concat([{ id: "second", state: "live", reconnects: 0, queue_secs: 2, has_key: true, uri_host: "rtmp://i/\u2026" }]);
  panel.render(state);
  ok(edit() === before, "adding a second destination remade the first one's row");
  eq(panel.querySelectorAll(".output-row").length, 2);
  state.outputs = [state.outputs[1]];
  panel.render(state);
  eq(panel.querySelectorAll(".output-row").length, 1);
  ok(!panel.textContent.includes("primary"), "a removed destination is still drawn");
  state.outputs = [];
  panel.render(state);
  ok(panel.textContent.includes("Nothing is being sent"), panel.textContent);
  panel.remove();
});

test("a destination waiting for its key offers the key and no reconnect", () => {
  // The core never dials a placeholder address, so a Reconnect there could
  // only ever answer that there is nothing to reconnect to.
  const state = { outputs: [{ id: "youtube", state: "connecting", reconnects: 0, queue_secs: 0, has_key: false, uri_host: "rtmp://a.rtmp.youtube.com/…" }] };
  const panel = document.createElement("gmx-outputs");
  panel.setClient({ state, onRender: () => () => {}, call: async () => ({}) });
  document.body.appendChild(panel);
  const buttons = () => [...panel.querySelectorAll(".output-row button")].map((b) => b.textContent);
  ok(buttons().includes("Add key"), buttons().join(", "));
  ok(!buttons().includes("Reconnect"), "a keyless destination offered Reconnect");
  state.outputs = [Object.assign({}, state.outputs[0], { has_key: true, state: "live" })];
  panel.render(state);
  ok(buttons().includes("Reconnect"), "the key is in and Reconnect did not come back");
  panel.remove();
});

test("the outputs panel reads the numbers back while there is a row to put them in", () => {
  // Nothing pushes a recording's megabytes or a link's buffer: a status is
  // sent when something changes and both of those change when nothing does.
  // The row used to say "0.0 MB sent to the file" for the length of a
  // recording. It is read back on a clock now, and only while a row is drawn
  // and the panel is on screen.
  const state = { outputs: [] };
  let reads = 0;
  const panel = document.createElement("gmx-outputs");
  panel.setClient({
    state,
    onRender: () => () => {},
    call: async () => ({}),
    refreshOutputs: async () => {
      reads += 1;
    },
  });
  document.body.appendChild(panel);
  eq(panel.timer, null, "there is nothing to follow and the core is being asked anyway");
  state.outputs = [
    { id: "rec", type: "record/output", state: "live", reconnects: 0, queue_secs: 0, has_key: true, uri_host: "record://programme/…", bytes_muxed: 0 },
  ];
  panel.render(state);
  ok(panel.timer, "a recording is on screen and nothing is reading its numbers back");
  panel.refresh();
  eq(reads, 1, "what the timer does did not reach the core");
  panel.setWorkspaceActive(false);
  eq(panel.timer, null, "a panel put away is still asking the core once a second");
  panel.remove();
});

test("an output's state is spelled out as the next thing to do about it", () => {
  eq(stateLabel({ state: "live", has_key: true }), "Live");
  eq(stateLabel({ state: "reconnecting", reconnects: 12, has_key: true }), "Reconnecting, attempt 12");
  eq(stateLabel({ state: "connecting", has_key: true }), "Connecting");
  eq(stateLabel({ state: "failed", has_key: true }), "Not sending");
  // The placeholder a preset wrote, which is the whole reason this reads in
  // words: "Reconnecting, attempt 47" tells nobody to go and paste a key.
  eq(stateLabel({ state: "reconnecting", reconnects: 47, has_key: false }), "Needs a stream key");
  eq(dotClass({ state: "reconnecting", has_key: false }), "failed");
  // An older core says nothing about keys, and must not be read as missing one.
  eq(stateLabel({ state: "live" }), "Live");
  eq(stateLabel({ state: "reconnecting", reconnects: 2 }), "Reconnecting, attempt 2");
});

test("a destination nothing ever answered at says so, not just how many goes it has had", () => {
  const host = "rtmp://127.0.0.1:1935/…";
  // Early on the count is the whole truth: a server coming back up is not
  // something to send anybody off to check cables over.
  eq(stalledAdvice({ state: "reconnecting", reconnects: 3, has_key: true, uri_host: host }), "");
  const said = stalledAdvice({ state: "reconnecting", reconnects: ADVICE_AFTER, has_key: true, uri_host: host });
  eq(said, "Nothing answered at rtmp://127.0.0.1:1935. Check the address and that the server is up.");
  // A missing key has its own answer already, and a live one has no problem.
  eq(stalledAdvice({ state: "reconnecting", reconnects: 99, has_key: false, uri_host: host }), "");
  eq(stalledAdvice({ state: "live", reconnects: 99, has_key: true, uri_host: host }), "");
});

test("the advice appears on the row and goes away again", () => {
  const row = (reconnects) => ({ id: "dead", state: "reconnecting", reconnects, queue_secs: 0, has_key: true, uri_host: "rtmp://127.0.0.1:1935/…" });
  const state = { outputs: [row(2)] };
  const panel = document.createElement("gmx-outputs");
  panel.setClient({ state, onRender: () => () => {}, call: async () => ({}) });
  document.body.appendChild(panel);
  const advice = () => panel.querySelector(".output-advice");
  ok(advice().hidden, "nothing to say after two goes");
  state.outputs = [row(ADVICE_AFTER + 5)];
  panel.render(state);
  ok(!advice().hidden && advice().textContent.includes("Nothing answered"), advice().textContent);
  // The row is not rebuilt for it, so a button held down is still there.
  state.outputs = [Object.assign(row(ADVICE_AFTER + 6), { state: "live" })];
  panel.render(state);
  ok(advice().hidden, "a destination that came up keeps saying nothing answered");
  panel.remove();
});

// The core's reason for a destination that is not connecting, as the row, the
// dot and the header say it. Before it, a refused key and a firewall both read
// "Reconnecting, attempt 3" while YouTube said "No data".
const refused = (over = {}) => Object.assign({
  id: "youtube", state: "reconnecting", reconnects: 2, queue_secs: 0, has_key: true, uri_host: "rtmp://127.0.0.1:19351/…",
  error: { reason: "refused", message: "127.0.0.1:19351 refused the connection: nothing there is taking streams. Check the server address and port, and that the server is running." },
}, over);

test("a destination the core gave a reason for says the reason, at once, in red", () => {
  eq(stateLabel(refused()), "Refused, trying again (2)");
  eq(stateLabel(refused({ error: { reason: "rejected", message: "m" } })), "Key turned away, trying again (2)");
  eq(stateLabel(refused({ error: { reason: "timed-out", message: "m" }, reconnects: 0 })), "No answer, trying again");
  eq(dotClass(refused()), "failed");
  ok(stalledAdvice(refused()).startsWith("127.0.0.1:19351 refused"), "the advice waited for ten attempts");
  // Live is live, whatever an older status still carries.
  eq(stateLabel(refused({ state: "live" })), "Live");
  eq(stalledAdvice(refused({ state: "live" })), "");
  // A missing key keeps its own words.
  eq(stateLabel(refused({ has_key: false })), "Needs a stream key");
});

test("the row puts the reason under the destination and takes it away when it connects", () => {
  const state = { outputs: [refused()] };
  const panel = document.createElement("gmx-outputs");
  panel.setClient({ state, onRender: () => () => {}, call: async () => ({}) });
  document.body.appendChild(panel);
  const advice = () => panel.querySelector(".output-advice");
  ok(!advice().hidden && advice().textContent.includes("refused the connection"), advice().textContent);
  ok(panel.querySelector(".output-row .dot.failed"), "the dot is not red");
  state.outputs = [refused({ state: "live", error: null })];
  panel.render(state);
  ok(advice().hidden, "a live destination still explains a failure");
  panel.remove();
});

test("the header pill says a destination is not sending, and why on hover", () => {
  eq(destinationsPill([]).text, "No destinations");
  const one = destinationsPill([refused()]);
  eq(one.text, "youtube is not sending");
  eq(one.kind, "failed");
  ok(one.title.includes("refused the connection"), one.title);
  eq(destinationsPill([refused(), refused({ id: "fb" })]).text, "2 destinations not sending");
  const mixed = destinationsPill([refused(), refused({ id: "fb", state: "live", error: null })]);
  eq(mixed.text, "1 destination live, 1 failing");
  eq(mixed.kind, "live");
  eq(destinationsPill([refused({ state: "connecting", reconnects: 0, error: null })]).text, "Destinations connecting");
  eq(destinationsPill([refused({ has_key: false, error: null })]).text, "Destinations need a key");
  eq(destinationsPill([{ id: "rec", type: "record/output", state: "live" }]).text, "No destinations");
  // The programme fed into a channel stays on this machine: with the
  // channel's only destination off, nothing is live anywhere.
  eq(destinationsPill([{ id: "to-channel-live", type: "rtmp/output", state: "live" }]).text, "No destinations");
});

test("after an add, the page says so when the destination goes live, and once", () => {
  let render = null;
  let offs = 0;
  const said = [];
  const client = { onRender: (fn) => ((render = fn), () => (offs += 1)) };
  const stop = followStart(client, "youtube", (t) => said.push(t));
  render({ outputs: [refused({ state: "connecting", error: null })] });
  eq(said, []);
  render({ outputs: [refused({ state: "live", error: null })] });
  render({ outputs: [refused({ state: "live", error: null })] });
  eq(said, ["youtube is live."]);
  eq(offs, 1, "it kept listening after it had said");
  stop();
  // A failure is the core's alert to make; following stops without a word.
  const quiet = [];
  followStart(client, "youtube", (t) => quiet.push(t));
  render({ outputs: [refused()] });
  render({ outputs: [refused({ state: "live", error: null })] });
  eq(quiet, []);
});

// ---------------------------------------------------------------- palette

test("the palette prefers a title that starts with what was typed", () => {
  const cmds = [
    { id: "a", title: "Take the armed tile", group: "Programme", run() {} },
    { id: "b", title: "Add a source", group: "Sources", run() {} },
    { id: "c", title: "Remove the selection", group: "Sources", run() {} },
  ];
  eq(rank(cmds, "take")[0].id, "a");
  eq(rank(cmds, "add")[0].id, "b");
  eq(rank(cmds, "zzz").length, 0);
});

test("a method whose params are a $ref still gets its fields", () => {
  // How nearly every method in the protocol is written: params point into the
  // document's $defs. Reading `properties` off the reference finds nothing,
  // which is what made the palette send {} for 91 of the 123 methods.
  const method = {
    name: "plugin.add",
    params: { $ref: "#/$defs/AddPluginRequest" },
    $defs: {
      AddPluginRequest: {
        type: "object",
        required: ["source"],
        properties: { source: { type: "string", title: "Source" } },
      },
    },
  };
  const schema = paramsSchema(method);
  ok(schema.properties && schema.properties.source, "the field came through");
  const form = new SchemaForm(schema, {});
  ok(form.el.querySelector("input"), "and the form drew a control for it");
});

test("a destructive method asks before it calls", () => {
  // core.shutdown takes no parameters, so its palette form has always worked
  // and its Call button was one click from the programme going off air.
  let calls = 0;
  const client = { call: async () => { calls += 1; return {}; } };
  const form = methodForm(
    client,
    { name: "core.shutdown", summary: "Stop the mixer.", destructive: true, params: { type: "object", properties: {} } },
    SchemaForm
  );
  const button = (label) => [...document.querySelectorAll("button")].find((b) => b.textContent === label);
  // The handler is async, but confirmModal is reached before its first await,
  // so the question is on screen by the time click() returns.
  button("Call").click();
  ok(document.body.textContent.includes("Are you sure?"), "it asked first");
  eq(calls, 0, "and called nothing while it waited");
  button("Cancel").click();
  eq(calls, 0, "Cancel means no");
  form.close();
});

test("a method that takes nothing still gets an empty form, not a broken one", () => {
  const schema = paramsSchema({ name: "core.shutdown", params: { type: "object", properties: {} } });
  eq(Object.keys(schema.properties || {}).length, 0);
});

// ------------------------------------------------ add source picker

/**
 * The picker that replaced four address boxes.
 *
 * Driven against a stubbed client rather than the core, because what is being
 * checked is what the modal draws and what it sends: that the categories are
 * on screen before discovery answers, that a found camera becomes a row whose
 * button sends the params the device already handed over, and that a category
 * whose plugin is missing offers to install it rather than naming a command.
 */
async function addSourcePickerSuite() {
  const { openPicker } = await import("../shell/picker-loader.js");
  // The device and address helpers live beside `kinds.js`, off the eager path.
  const kinds = Object.assign({}, await import("../client/kinds.js"), await import("../client/devices.js"));

  /** A client that answers from a table and remembers what it was asked. */
  function stub(over) {
    const answers = Object.assign(
      {
        "core.api": {
          kinds: {
            source: [
              { id: "file/source" },
              { id: "browser/source" },
              { id: "rtmp/source" },
              { id: "hls/source" },
              { id: "exec/source" },
              { id: "test/source" },
            ],
          },
        },
        "plugin.list": { plugins: [] },
        "device.discover": { candidates: [] },
        "media.list": { items: [] },
        "source.add": (p) => ({ id: "added", uri: p.uri, name: p.name }),
      },
      over
    );
    return {
      calls: [],
      state: { sources: [] },
      call(method, params) {
        this.calls.push([method, params]);
        const answer = answers[method];
        if (answer === undefined) return Promise.reject(new Error(`no stub for ${method}`));
        return Promise.resolve(typeof answer === "function" ? answer(params) : answer);
      },
      sent(method) {
        const hit = this.calls.find((c) => c[0] === method);
        return hit ? hit[1] : null;
      },
    };
  }

  const CAMERA_PLUGIN = {
    name: "camera",
    version: "0.1.0",
    description: "A USB or built in camera as a source",
    enabled: true,
    provides: ["camera/source", "camera/devices"],
  };
  const railTitles = (m) => [...m.el.querySelectorAll(".picker-rail button")].map((b) => b.textContent.trim());
  const panelText = (m) => m.el.querySelector(".picker-panel").textContent;
  const buttonSaying = (m, text) =>
    [...m.el.querySelectorAll(".picker-panel button")].find((b) => b.textContent.includes(text));

  // ------------------------------------------------------------ the table

  // The bug: `loadKinds` answered the moment `core.api` yielded anything, and
  // `core.api` always yields something, so a camera plugin could be installed
  // and running and the picker still showed four address boxes.
  const catalogue = await kinds.loadKinds(stub({ "plugin.list": { plugins: [CAMERA_PLUGIN] } }), "source");

  test("a plugin's source kind reaches the picker even though the core named its own", () => {
    ok(catalogue.some((k) => k.id === "camera/source"), "the plugin's kind is in the catalogue");
    ok(catalogue.some((k) => k.id === "file"), "and the built in kinds are still there");
    ok(!catalogue.some((k) => k.id === "camera/devices"), "a device provide is not something to add");
  });

  test("a kind lands in the category an operator would look in", () => {
    const camera = { id: "camera/source", provides: ["camera/source"] };
    eq(kinds.categoryOf(camera), "cameras");
    eq(kinds.categoryOf({ id: "page", provides: ["browser/source"] }), "web");
    eq(kinds.categoryOf({ id: "test", provides: ["test/source"] }), "test");
    // Anything nobody has placed is still offered, at the bottom.
    eq(kinds.categoryOf({ id: "odd/source", provides: ["odd/source"] }), "more");
  });

  test("a candidate is already a source.add request", () => {
    const req = kinds.addRequestFor({
      type: "camera/source",
      name: "Logitech BRIO",
      params: { device: "/dev/video0", label: "Logitech BRIO" },
    });
    // A kind named outright has no address, and the core still keys an id off
    // `uri`, so the type goes there. `gmx ctl source add --type` does the same.
    eq(req.uri, "camera/source");
    eq(req.type, "camera/source");
    eq(req.name, "Logitech BRIO");
    eq(req.device, "/dev/video0");
    eq(kinds.addRequestFor({ type: "ndi/source", params: { uri: "ndi://hall" } }).uri, "ndi://hall");
  });

  test("a device that is already a source is not offered twice", () => {
    const candidate = { type: "camera/source", name: "Logitech BRIO", params: { device: "/dev/video0" } };
    const sources = [{ id: "logitech-brio", name: "Logitech BRIO", uri: "camera/source" }];
    ok(kinds.alreadyAdded(sources, candidate), "the name it was added under");
    const other = { type: "camera/source", name: "MacBook Pro Camera", params: { device: "1" } };
    // Every camera on a machine shares the one URI, so the URI must not be
    // allowed to answer this on its own.
    ok(!kinds.alreadyAdded(sources, other), "a second camera is still on offer");
  });

  test("a source is matched by the address the core publishes, which is cut after the host", () => {
    // `safe_uri_label` in the protocol crate: what a client is ever shown.
    ok(kinds.sameAddress("test://smpte/…", "test://smpte"), "a pattern is found under its cut address");
    ok(kinds.sameAddress("test://smpte", "test://smpte"), "and under its whole one");
    ok(!kinds.sameAddress("test://ball/…", "test://smpte"), "another pattern is another source");
    // Two files both read file:///… and two streams on one host read the same,
    // so the cut form must never be taken for either.
    ok(!kinds.sameAddress("file:///…", "file:///media/a.mp4"), "a file is not matched by its cut address");
    ok(!kinds.sameAddress("rtmp://host/…", "rtmp://host/live/key"), "nor a stream");
  });

  test("the by hand form offers the cameras this machine has, by name", () => {
    const schema = { properties: { device: { type: "string", title: "Camera" }, label: { type: "string" } } };
    const found = [
      { type: "camera/source", name: "MacBook Pro Camera", params: { device: "6C70-0001" } },
      { type: "audio-device/source", name: "Microphone", params: { device: "BuiltIn" } },
    ];
    const made = kinds.withDeviceChoices(schema, "camera/source", found);
    eq(made.properties.device.enum, ["", "6C70-0001"]);
    eq(made.properties.device["x-gmx-labels"], ["The first one found", "MacBook Pro Camera"]);
    ok(!schema.properties.device.enum, "the plugin's own schema is left as it was");
    // Nothing of this kind found: the box stays a box, so an id can be typed.
    ok(!kinds.withDeviceChoices(schema, "camera/source", []).properties.device.enum);
    ok(!kinds.withDeviceChoices(schema, "ndi/source", found).properties.device.enum);
    // A device already set that is not plugged in now is still in the list.
    eq(kinds.withDeviceChoices(schema, "camera/source", found, "old-cam").properties.device.enum, ["", "6C70-0001", "old-cam"]);
    eq(kinds.withDeviceChoices(schema, "camera/source", found, { device: "old-cam" }).properties.device.enum, ["", "6C70-0001", "old-cam"]);
    ok(!made.properties.label.enum, "a label is a name for the person, never a list");
    // A screen is picked by a number, which has no empty choice.
    const screen = { properties: { monitor: { type: "integer", title: "Monitor" }, label: { type: "string" } } };
    const screens = [{ type: "screen/source", name: "The whole screen", params: { monitor: 0 } }, { type: "screen/source", name: "Second display", params: { monitor: 1 } }];
    const picked = kinds.withDeviceChoices(screen, "screen/source", screens);
    eq(picked.properties.monitor.enum, [0, 1]);
    eq(picked.properties.monitor["x-gmx-labels"], ["The whole screen", "Second display"]);
  });

  test("a camera's sizes are a list with Automatic first", () => {
    const schema = {
      properties: {
        device: { type: "string", title: "Camera" },
        resolution: { type: "string", title: "Size", "x-gmx-group": "Advanced" },
      },
    };
    const found = [
      { type: "camera/source", name: "MacBook Pro Camera", params: { device: "6C70", label: "MacBook Pro Camera", sizes: ["1920x1080", "1280x720", "1080x1920", "1552x1552"] } },
      { type: "camera/source", name: "Other Camera", params: { device: "other", label: "Other Camera", sizes: ["640x480"] } },
    ];
    const made = kinds.withDeviceChoices(schema, "camera/source", found);
    eq(made.properties.resolution.enum, ["", "1920x1080", "1280x720", "1080x1920", "1552x1552"]);
    eq(made.properties.resolution["x-gmx-labels"], ["Automatic (recommended)", "1920 x 1080, wide", "1280 x 720, wide", "1080 x 1920, tall", "1552 x 1552, square"]);
    eq(made.properties.resolution.description, "Automatic takes the wide size closest to the canvas.");
    ok(!("x-gmx-group" in made.properties.resolution), "the list sits on the form, not in Advanced");
    // The sizes follow the current device, not the first one found.
    const other = kinds.withDeviceChoices(schema, "camera/source", found, { device: "other" });
    eq(other.properties.resolution.enum, ["", "640x480"]);
    eq(other.properties.resolution["x-gmx-labels"], ["Automatic (recommended)", "640 x 480, wide"]);
    // A resolution the camera no longer offers is kept, under its own name.
    const kept = kinds.withDeviceChoices(schema, "camera/source", found, { device: "6C70", resolution: "800x600" });
    eq(kept.properties.resolution.enum[kept.properties.resolution.enum.length - 1], "800x600");
    eq(kept.properties.resolution["x-gmx-labels"][kept.properties.resolution["x-gmx-labels"].length - 1], "800x600");
    // Without a resolution box there is nothing to list.
    const plain = kinds.withDeviceChoices({ properties: { device: { type: "string" } } }, "camera/source", found);
    ok(!plain.properties.resolution, "no resolution box means no resolution list");
  });

  test("a schema that marks nothing advanced still opens on what a first visit needs", () => {
    // An older installed plugin's schema has no `x-gmx-group` at all, and its
    // list of GStreamer element names stood beside the camera on the form.
    const old = { properties: { device: { type: "string" }, element: { type: "string", enum: ["", "avfvideosrc"] }, framerate: { type: "integer" }, name: { type: "string" } } };
    const folded = kinds.foldAdvanced(JSON.parse(JSON.stringify(old)));
    eq(folded.properties.element["x-gmx-group"], "Advanced");
    eq(folded.properties.framerate["x-gmx-group"], "Advanced");
    ok(!folded.properties.device["x-gmx-group"], "which camera is never advanced");
    ok(!folded.properties.name["x-gmx-group"], "nor is what to call it");
    // A plugin that has said which are advanced is believed, all of it.
    const said = { properties: { device: { type: "string" }, gain: { type: "number" }, element: { type: "string", "x-gmx-group": "Advanced" } } };
    ok(!kinds.foldAdvanced(said).properties.gain["x-gmx-group"], "a plugin's own grouping was overruled");
    // A required field stays in view whatever it is called.
    const must = { required: ["bitrate"], properties: { bitrate: { type: "integer" }, tune: { type: "string" } } };
    const basic = { properties: { uri: { type: "string" }, superimpose: { type: "string", "x-gmx-basic": true }, gain: { type: "number" } } };
    const eased = kinds.foldAdvanced(basic);
    ok(!eased.properties.superimpose["x-gmx-group"], "a field marked basic stays on the first visit");
    eq(eased.properties.gain["x-gmx-group"], "Advanced", "the rest still folds");
    const kept = kinds.foldAdvanced(must);
    ok(!kept.properties.bitrate["x-gmx-group"] && kept.properties.tune["x-gmx-group"] === "Advanced");
    // The sizes a camera offers are for the form, never part of the request.
    const req = kinds.addRequestFor({ type: "camera/source", name: "Cam", params: { device: "d", sizes: ["1920x1080"] } });
    ok(!("sizes" in req), "sizes were sent to source.add");
  });

  test("the size a device advertises is read wherever it put it", () => {
    eq(kinds.candidateSize({ params: { width: 1920, height: 1080 } }), "1920 x 1080");
    eq(kinds.candidateSize({ params: { best_size: [1280, 720] } }), "1280 x 720");
    eq(kinds.candidateSize({ params: { device: "/dev/video0" } }), "");
  });

  const listed = await kinds.pluginSourceFor(
    stub({ "plugin.search": { results: [{ name: "camera", source: "./plugins/camera" }] } }),
    "camera"
  );
  const unlisted = await kinds.pluginSourceFor(stub({}), "camera");

  test("a marketplace decides what plugin.add is sent, and there is a fallback", () => {
    eq(listed, "./plugins/camera");
    eq(unlisted, "camera", "a mixer that knows no marketplace asks for the plugin that ships with it");
  });

  // ------------------------------------------------------------ the modal

  let held = null;
  const looking = stub({
    "plugin.list": { plugins: [CAMERA_PLUGIN] },
    "device.discover": () => new Promise((resolve) => (held = resolve)),
  });
  const cameras = await openPicker(looking, "source", { category: "cameras" });

  test("every category is on screen before any hardware has answered", () => {
    eq(railTitles(cameras), [
      "Cameras",
      "Screens and windows",
      "Microphones and audio",
      "Video and images",
      "Text and tickers",
      "Graphics",
      "Web pages",
      "Streams and feeds",
      "Test patterns",
      "More",
    ]);
    ok(panelText(cameras).includes("Looking for devices"), "and it says what it is doing");
    ok(held, "discovery was asked, and the modal did not wait for it");
  });

  held({
    candidates: [
      {
        type: "camera/source",
        name: "Fake Camera 1",
        params: { device: "/dev/video0", label: "Fake Camera 1", width: 1920, height: 1080 },
      },
    ],
  });
  await waitFor(() => panelText(cameras).includes("Fake Camera 1"), 2000, "the camera row to appear");

  test("a found camera is a row with its name, its size and one button", () => {
    ok(panelText(cameras).includes("1920 x 1080"), "the size it advertises");
    const row = cameras.el.querySelector(".picker-row");
    ok(row.querySelector("svg"), "a kind icon");
    eq(row.querySelector("button").textContent, "Add");
  });

  cameras.el.querySelector(".picker-row button").click();
  await waitFor(() => looking.sent("source.add"), 2000, "the add to be sent");

  test("Add sends the params the device handed over, and the name defaults to the device", () => {
    const sent = looking.sent("source.add");
    eq(sent.type, "camera/source");
    eq(sent.uri, "camera/source");
    eq(sent.name, "Fake Camera 1");
    eq(sent.device, "/dev/video0");
  });

  await waitFor(() => panelText(cameras).includes("Added"), 2000, "the row to settle");

  test("a device that has just been added says so and cannot be added again", () => {
    const button = cameras.el.querySelector(".picker-row button");
    eq(button.textContent, "Added");
    ok(button.disabled, "and it is disabled");
  });

  test("typing searches across every category at once", () => {
    const search = cameras.el.querySelector(".picker-head input");
    search.value = "bars";
    search.dispatchEvent(new Event("input"));
    const text = panelText(cameras);
    ok(text.includes("Test patterns"), "the category it was found in is named");
    ok(text.includes("Colour bars"), "and the pattern is there");
    ok(!text.includes("Fake Camera 1"), "what does not match is gone");
    search.value = "rtmp";
    search.dispatchEvent(new Event("input"));
    ok(panelText(cameras).includes("Incoming stream"), "a kind's description is searched too");
    search.value = "";
    search.dispatchEvent(new Event("input"));
  });

  [...cameras.el.querySelectorAll(".picker-rail button")]
    .find((b) => b.textContent.includes("Test patterns"))
    .click();
  buttonSaying(cameras, "Add").click();
  await waitFor(() => looking.calls.filter((c) => c[0] === "source.add").length === 2, 2000, "the second add");

  test("a test pattern is one click and needs no typing", () => {
    const sent = looking.calls.filter((c) => c[0] === "source.add")[1][1];
    eq(sent.uri, "test://smpte");
    eq(sent.name, "Colour bars");
  });

  cameras.close();

  // ------------------------------------------------------------ installing

  const bare = stub({
    "plugin.list": { plugins: [] },
    "setup.start": { piece: "camera", title: "Cameras", state: "ready", message: "Cameras are ready." },
  });
  const missing = await openPicker(bare, "source", { category: "cameras" });
  await waitFor(() => bare.sent("setup.start"), 2000, "the set up to be asked for");

  test("opening a category whose plugin is missing sets it up, with no install button", () => {
    eq(bare.sent("setup.start").piece, "camera");
    ok(!buttonSaying(missing, "Install camera support"), "no separate install step");
    ok(!/plugin|camera support/.test(panelText(missing)), "and no internal names: " + panelText(missing));
  });

  await waitFor(() => bare.calls.filter((c) => c[0] === "device.discover").length >= 1, 2000, "a rescan");

  test("once it is ready the picker looks for devices", () => {
    ok(bare.calls.filter((c) => c[0] === "device.discover").length >= 1);
    ok(!bare.sent("plugin.add"), "plugin.add is not the path for a piece the mixer carries");
  });

  missing.close();

  // ------------------------------------------------------------ the library

  const withMedia = stub({
    "media.list": { items: [{ name: "opener.mp4", path: "/srv/media/opener.mp4", size_bytes: 4096 }] },
  });
  const files = await openPicker(withMedia, "source", { category: "files" });
  await waitFor(() => panelText(files).includes("opener.mp4"), 2000, "the library listing");

  test("the files category has a real browser picker and a separate mixer path option", () => {
    ok(files.el.querySelector('input[type="file"]'), "a real local file input");
    ok(buttonSaying(files, "Browse files"), "the browser file chooser");
    ok(buttonSaying(files, "Enter path"), "a separate existing mixer path form");
  });

  buttonSaying(files, "Add").click();
  await waitFor(() => withMedia.sent("source.add"), 2000, "the clip to be added");

  test("a library clip is added by its path, under its own name", () => {
    eq(withMedia.sent("source.add").uri, "/srv/media/opener.mp4");
    eq(withMedia.sent("source.add").name, "opener.mp4");
  });

  files.close();
}

// ------------------------------------------------------- scoped sources

/**
 * The tray scoped to one scene: what it shows, what it does with a source it
 * has just added, and what it asks before one replaces a scene on air.
 *
 * Driven through the panel's own prototype against a stubbed `gmx-scenes` on
 * the page, the way the number keys are, because the DOM lookup is half of
 * what these methods do.
 */
async function scopedSourcesSuite() {
  window.godwinmixPanels = window.godwinmixPanels || [];
  const { default: SourcesPanel } = await import("../panels/sources/panel.js");
  const { openForm } = await import("../shell/picker-loader.js");
  const { setFocusedScene } = await import("../shell/focus.js");
  const { setSetting } = await import("../shell/settings.js");

  let summaries = [];
  const added = [];
  const node = document.createElement("gmx-scenes");
  // The real element would build itself on append and it has no client here.
  node.built = true;
  node.scenes = {
    supported: true,
    scenes: () => summaries,
    summary: (id) => summaries.find((x) => x.id === id || x.name === id) || null,
    itemAdd: async (scene, content) => {
      added.push([scene, content]);
    },
    reread: async () => {},
    undo: { record: () => {} },
  };
  document.body.appendChild(node);

  const state = { sources: [{ id: "cam1", uri: "a" }, { id: "cam2", uri: "b" }, { id: "slides", uri: "c" }] };
  const tray = {
    scope: "scene",
    filter: "",
    client: { state: { scene: null } },
    render: () => {},
    sources: SourcesPanel.prototype.sources,
    scopedTo: SourcesPanel.prototype.scopedTo,
    focusedSummary: SourcesPanel.prototype.focusedSummary,
    sceneClient: SourcesPanel.prototype.sceneClient,
    readingScenes: SourcesPanel.prototype.readingScenes,
    untouchedScene: SourcesPanel.prototype.untouchedScene,
    place: SourcesPanel.prototype.place,
    askBeforeTake: SourcesPanel.prototype.askBeforeTake,
  };
  const shown = () => tray.sources(state).map((x) => x.id);

  summaries = [
    { id: "wide", name: "Wide", items: 2, sources: ["cam1", "slides"] },
    { id: "two", name: "Two box", items: 2, sources: ["cam1", "cam2"] },
  ];
  setFocusedScene("wide");

  test("in scene scope the tray keeps only what the focused scene draws", () => {
    eq(shown(), ["cam1", "slides"]);
  });

  test("the filter still applies inside the scope", () => {
    tray.filter = "slides";
    eq(shown(), ["slides"]);
    tray.filter = "";
  });

  test("an old all sources preference cannot bypass the selected scene", () => {
    tray.scope = "all";
    eq(shown(), ["cam1", "slides"]);
    tray.scope = "scene";
  });

  test("a deleted scene focus falls back to the first remaining scene", () => {
    setFocusedScene("deleted");
    eq(shown(), ["cam1", "slides"]);
  });

  test("a collection with no scenes in it falls back to all", () => {
    summaries = [];
    setFocusedScene("wide");
    eq(shown(), ["cam1", "cam2", "slides"]);
  });

  // Issue 15: after a reload the tray showed every source in the mixer until
  // the scene list arrived, which read as removed sources coming back.
  test("scenes not read yet show nothing rather than every source", () => {
    summaries = [];
    node.scenes.loaded = false;
    eq(shown(), []);
    node.scenes.loaded = true;
    eq(shown(), ["cam1", "cam2", "slides"]);
    delete node.scenes.loaded;
  });

  test("an emptied scene stays empty once the scenes are read", () => {
    summaries = [{ id: "default", name: "Default scene", items: 0, sources: [] }];
    setFocusedScene("default");
    node.scenes.loaded = true;
    eq(shown(), []);
    delete node.scenes.loaded;
    summaries = [];
    setFocusedScene("wide");
  });

  // ---------------------------------------------- adding from inside a scope

  const order = [];
  const client = {
    call: async (method, params) => {
      order.push(method);
      return { id: "cam9", name: "Cam 9", uri: params.uri };
    },
  };
  const kind = {
    id: "stub",
    title: "Stub source",
    description: "A kind that exists for this test and nowhere else.",
    schema: { type: "object", properties: { uri: { type: "string", title: "Address" } } },
    build: (values) => ({ uri: values.uri }),
  };
  const answers = [];
  const form = await openForm(client, "source", kind, { uri: "rtmp://x/y" }, {
    onAdded: (status) => {
      order.push("onAdded");
      answers.push(status);
    },
  });
  [...form.el.querySelectorAll("button")].find((b) => b.textContent === "Add").click();
  await waitFor(() => answers.length > 0, 2000, "the picker to call onAdded");

  test("the picker hands the source it just made to whoever opened it", () => {
    eq(order, ["source.add", "onAdded"], "and only once source.add has answered");
    eq(answers[0].id, "cam9", "with the id the mixer assigned");
  });

  summaries = [{ id: "default", name: "Default", items: 0, sources: [] }];
  added.length = 0;
  await tray.place(null, { id: "cam9" });
  const untouched = added.slice();

  summaries = [{ id: "default", name: "Default", items: 1, sources: ["cam1"] }];
  added.length = 0;
  await tray.place(null, { id: "cam9" });
  const started = added.slice();

  summaries = [
    { id: "a", name: "A", items: 0, sources: [] },
    { id: "b", name: "B", items: 0, sources: [] },
  ];
  added.length = 0;
  await tray.place(null, { id: "cam9" });
  const two = added.slice();

  test("the one empty scene a fresh mixer boots with takes the first source", () => {
    eq(untouched, [["default", { source: "cam9" }]]);
  });

  test("a scene somebody has already put something in is left alone", () => {
    eq(started, [], "All means all once the scene is not untouched");
  });

  test("and a collection of more than one scene is never guessed at", () => {
    eq(two, []);
  });

  // ----------------------------------------------- taking a bare source

  summaries = [{ id: "wide", name: "Wide", items: 3, sources: [] }];
  tray.client = { state: { scene: "Wide" } };
  const asked = tray.askBeforeTake();
  const wasAsked = document.body.textContent.includes("Are you sure?");
  const cancel = [...document.querySelectorAll(".dialog button")].find((b) => b.textContent === "Cancel");
  if (cancel) cancel.click();
  const answer = await asked;

  test("a source that would replace a live scene of three asks first", () => {
    ok(wasAsked, "nothing was asked");
    eq(answer, false, "Cancel means the take does not happen");
  });

  summaries = [{ id: "solo", name: "Solo", items: 1, sources: [] }];
  tray.client = { state: { scene: "Solo" } };
  const oneItem = await tray.askBeforeTake();

  summaries = [{ id: "wide", name: "Wide", items: 3, sources: [] }];
  tray.client = { state: { scene: null } };
  const nothingLive = await tray.askBeforeTake();

  tray.client = { state: { scene: "Wide" } };
  setSetting("confirmTake", false);
  const switchedOff = await tray.askBeforeTake();
  setSetting("confirmTake", true);

  test("nothing is asked when there is nothing to lose", () => {
    ok(oneItem, "a scene of one item is that one source, so there is nothing to replace");
    ok(nothingLive, "a source on air rather than a scene");
    ok(switchedOff, "and the setting switches the question off entirely");
    ok(!document.body.textContent.includes("Are you sure?"), "no question was left on screen");
  });

  // The page goes on to drive the real panels against a real core, and the
  // focus is remembered on the device the tests run on.
  setFocusedScene(null);
  // Element.remove, not the panel's own remove(ids), which once the scenes
  // panel is defined is what node.remove means, and removes scenes instead.
  Element.prototype.remove.call(node);
}

// ------------------------------------------------------- the source drawer

test("the drawer does not offer an address source.set cannot change", () => {
  const kind = {
    type: "object",
    required: ["uri"],
    properties: { uri: { type: "string" }, name: { type: "string" } },
  };
  const settable = settableOnly(kind);
  ok(!("uri" in settable.properties), "uri is gone");
  ok(settable.required.indexOf("uri") === -1, "and it is not required either");
  ok("name" in settable.properties, "what can be set is still there");
});

test("what the drawer sends is split the way source.set reads it", () => {
  const req = setRequest("cam1", { name: "Wide", color: "#fff", superimpose: "auto", uri: undefined });
  eq(req.id, "cam1");
  eq(req.name, "Wide");
  eq(req.color, "#fff");
  // Anything the request has no field for goes to params, which source.set
  // merges, rather than to the top level, where serde drops it in silence.
  eq(req.params.superimpose, "auto");
  ok(!("superimpose" in req), "it did not go out at the top level");
  ok(!("uri" in req), "an undefined value is left out");
});

test("a web page's hardware decoding switch goes to params.gpu, and only when it is on", async () => {
  const { SOURCE_KINDS } = await import("../client/kinds.js");
  const page = SOURCE_KINDS.find((k) => k.id === "page");
  eq(page.schema.properties.gpu.type, "boolean");
  eq(page.schema.properties.gpu.default, false);
  eq(page.build({ uri: "https://example.org", gpu: true }).gpu, true);
  ok(!("gpu" in page.build({ uri: "https://example.org", gpu: false })), "off is the default and is not sent");
  const req = setRequest("yt", { gpu: true });
  eq(req.params.gpu, true);
  ok(!("gpu" in req), "it is a param of the page, not a field of source.set");
});

// -------------------------------------------------- producer preview

test("the stream bit tells the armed scene from the mosaic", () => {
  const frame = (seq) => {
    const buf = new ArrayBuffer(HEADER_BYTES + 2);
    const view = new DataView(buf);
    view.setUint32(0, seq, true);
    view.setUint32(4, 99, true);
    new Uint8Array(buf).set([0xff, 0xd8], HEADER_BYTES);
    return parseFrame(buf);
  };
  const mosaic = frame(12);
  ok(!mosaic.preview, "a mosaic frame is what it always was");
  eq(mosaic.seq, 12);
  eq(mosaic.layout, 99);
  // The same counter with the top bit set is the preview, and the counter
  // still reads 12: the bit is the stream, not part of the number.
  const preview = frame((12 | PREVIEW_STREAM) >>> 0);
  ok(preview.preview, "the stream bit was not read");
  eq(preview.seq, 12);
});

test("a preview frame goes to the preview, never onto the mosaic tiles", () => {
  const client = new Client({ name: "test" }, new Store());
  const seen = [];
  client.on("preview-frame", () => seen.push("preview"));
  client.on("frame", () => seen.push("mosaic"));
  const pushed = [];
  client.sheet.push = (f) => pushed.push(["sheet", f]);
  client.preview.push = (f) => pushed.push(["picture", f]);
  client.handleFrame({ preview: true, seq: 1, layout: 0, jpeg: new Uint8Array([0xff]) });
  client.handleFrame({ preview: false, seq: 2, layout: 7, jpeg: new Uint8Array([0xff]) });
  eq(seen, ["preview", "mosaic"]);
  eq(pushed.map((p) => p[0]), ["picture", "sheet"]);
});

test("the preview is painted whole, with no layout to wait for", () => {
  const painter = new PicturePainter();
  const bitmap = document.createElement("canvas");
  bitmap.width = 2;
  bitmap.height = 2;
  const brush = bitmap.getContext("2d");
  brush.fillStyle = "#00ff00";
  brush.fillRect(0, 0, 2, 2);
  painter.bitmap = bitmap;
  const target = document.createElement("canvas");
  target.width = 2;
  target.height = 2;
  const detach = painter.attach(target);
  eq([...target.getContext("2d").getImageData(0, 0, 1, 1).data], [0, 255, 0, 255]);
  detach();
  ok(!painter.wanted, "letting go stops the painting");
  painter.destroy();
});

test("a snapshot does not take the armed scene away again", () => {
  // The status document has no field for the armed scene, and asking for the
  // preview stream re-subscribes, which brings a fresh snapshot with it. A
  // snapshot that cleared what was armed made the pane appear and go dark
  // again in the same second.
  const client = new Client({ name: "test", subscribe: () => Promise.resolve({}) }, new Store());
  client.handleEvent("preview.changed", { scene: "Two box" });
  client.handleEvent("snapshot", { state: { program: "cam1", sources: [] }, seq: 4 });
  eq(client.state.preview, "Two box");
  // Disarming still clears it, and a status that does name one still wins.
  client.handleEvent("preview.changed", { scene: null });
  eq(client.state.preview, null);
  client.handleEvent("snapshot", { state: { preview: "cam2", sources: [] }, seq: 5 });
  eq(client.state.preview, "cam2");
});

test("the pane beside the programme asks the core for ext.preview", () => {
  // `want` keys are `ext` keys: the armed scene is only composited while a
  // client has asked for it by name, so a pane that asked for the wrong one
  // would show black for ever.
  const client = new Client({ name: "test", subscribe: () => Promise.resolve({}) }, new Store());
  const want = client.want("preview", { fps: 8, width: 640 });
  eq(client.extSpec(), { preview: { fps: 8, width: 640 } });
  // Two askers are one subscription at the widest of them, as the mosaic is.
  const second = client.want("preview", { fps: 8, width: 960 });
  eq(client.extSpec().preview.width, 960);
  second.release();
  want.release();
  eq(client.extSpec(), {});
});

// ------------------------------------------------------- programme monitor

test("the monitor subscribes before the mosaic has told it which cell is the programme", () => {
  // Before anybody subscribes the core reports no cells at all, because the
  // mosaic only exists while something is subscribed. Waiting for the cell
  // before subscribing was waiting for ever whenever the source tiles were
  // showing icons, which is what the church preset ships.
  const cold = { multiview: { enabled: true, cols: 0, rows: 0, cells: [] } };
  ok(mosaicWanted(cold, true), "wanted with no cells reported yet");
  ok(!mosaicWanted(cold, false), "but not while the pane is scrolled out of view");
  ok(!mosaicWanted({ multiview: { enabled: false, cells: [] } }, true), "and not with multiview switched off");
});

// ---------------------------------------------------------------- scene tabs

/**
 * The tab strip in the Scenes panel, against a stubbed scene list.
 *
 * What is worth testing here is the gesture, not the markup. A tile takes on a
 * single click; a tab must not, or a strip under the operator's thumb cuts the
 * programme every time somebody looks at a scene. The only thing in this view
 * allowed to reach `program.take` is the button that says Take.
 */
async function sceneTabsSuite() {
  window.godwinmixPanels = window.godwinmixPanels || [];
  const { default: ScenesPanel } = await import("../panels/scenes/panel.js");
  const { focusedScene, setFocusedScene } = await import("../shell/focus.js");

  test("the focused scene is remembered, and a scene that went away is not", () => {
    setFocusedScene("wide");
    eq(focusedScene(), "wide");
    eq(focusedScene(["wide", "two-box"]), "wide");
    eq(focusedScene(["two-box"]), null, "an id that is not in the collection any more");
    setFocusedScene(null);
    eq(focusedScene(), null);
  });

  const summaries = [
    { id: "wide", name: "Wide", items: 2 },
    { id: "two-box", name: "Two box", items: 1 },
  ];
  const calls = [];
  // A real store, because the scene session files the name of the scene on air
  // in it and the panel reads the programme out of it.
  const store = new Store();
  store.patch({ connected: true });
  const client = {
    store,
    state: store.state,
    call: (method, params) => {
      calls.push({ method, params });
      return Promise.resolve({});
    },
    on: () => () => {},
    onRender: () => () => {},
  };
  const panel = new ScenesPanel();
  panel.setClient(client);
  // The list `scene.list` would have answered with, filed by hand so the panel
  // has scenes without a core behind it.
  panel.scenes.summaries = summaries;
  panel.scenes.start = () => Promise.resolve(summaries);
  panel.scenes.refresh = () => Promise.resolve(summaries);
  document.body.appendChild(panel);
  panel.setView("tabs");

  test("a tab per scene, with its item count, and the focus seeded from the first", () => {
    eq(panel.tabs.size, 2);
    eq(panel.tabs.get("two-box").textContent, "Two box1", "the name and then the count");
    eq(focusedScene(), "wide", "nothing was remembered, so the first scene is the one in hand");
  });

  test("a click on a tab moves the focus and puts nothing on air", () => {
    calls.length = 0;
    panel.tabs.get("two-box").click();
    eq(focusedScene(), "two-box");
    ok(!calls.some((c) => c.method === "program.take"), `it called ${JSON.stringify(calls.map((c) => c.method))}`);
    ok(panel.tabs.get("two-box").classList.contains("on"), "the focused tab reads as the one in hand");
  });

  test("a double click on a tab opens the composer on that scene", () => {
    const opened = [];
    panel.open = (id) => opened.push(id);
    panel.tabs.get("wide").dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    eq(opened, ["wide"]);
  });

  test("every scene has a pencil beside its tab that opens the composer and takes nothing", () => {
    const opened = [];
    panel.open = (id) => opened.push(id);
    calls.length = 0;
    const tab = panel.tabs.get("wide");
    ok(tab.textContent.includes("Wide"), "the tab kept its name: " + tab.textContent);
    const pencil = tab.parentElement.querySelector("button.scene-edit");
    ok(pencil, "no pencil beside the tab");
    ok(!tab.contains(pencil), "a button inside a button is not valid and does not click");
    ok(/Wide/.test(pencil.getAttribute("aria-label") || ""), "the pencil has to say which scene it edits");
    pencil.click();
    eq(opened, ["wide"]);
    eq(calls.filter((c) => c.method === "program.take").length, 0, "the pencil put something on air");
    // And on a tile, beside the add button it must not have displaced.
    const made = panel.buildTile({ id: "wide", name: "Wide" });
    ok(made.face.querySelector("button.scene-edit"), "no pencil on the tile");
    ok(made.face.querySelector("button.scene-add-source"), "the tile lost its add button");
  });

  // Outside Studio mode, which is now where a new browser starts.
  const { settings: tabSettings, setSetting: setTabSetting } = await import("../shell/settings.js");
  test("the Take button puts the focused scene on air", () => {
    const studioWas = tabSettings().producer;
    setTabSetting("producer", false);
    calls.length = 0;
    setFocusedScene("two-box");
    panel.take.click();
    setTabSetting("producer", studioWas);
    eq(calls.filter((c) => c.method === "program.take").map((c) => c.params.scene), ["two-box"]);
  });

  // The tester's report: in tiles, Sources stayed on the newest scene whatever
  // was clicked, because a tile armed or took without moving the focus.
  const tap = (node) => { point(node, "pointerdown", 1, 1); point(node, "pointerup", 1, 1); };
  const methods = () => calls.map((c) => `${c.method} ${c.params && c.params.scene}`);
  test("a click on a tile moves the focus, and outside Studio mode takes it", () => {
    const studioWas = tabSettings().producer;
    setTabSetting("producer", false);
    panel.setView("tiles");
    setFocusedScene("two-box");
    calls.length = 0;
    tap(panel.tiles.get("wide").face);
    setTabSetting("producer", studioWas);
    eq(focusedScene(), "wide", "Sources would still list the scene focused before");
    eq(methods(), ["program.take wide"]);
  });

  test("in Studio mode a tile and a tab both focus the scene and arm it for Preview", () => {
    const studioWas = tabSettings().producer;
    setTabSetting("producer", true);
    calls.length = 0;
    panel.setView("tiles");
    tap(panel.tiles.get("two-box").face);
    eq(focusedScene(), "two-box", "the tile");
    eq(document.body.dataset.chosen, "two-box", "Preview is told which scene was picked here");
    panel.setView("tabs");
    panel.tabs.get("wide").click();
    eq(focusedScene(), "wide", "the tab");
    eq(document.body.dataset.chosen, "wide");
    setTabSetting("producer", studioWas);
    delete document.body.dataset.chosen;
    eq(methods(), ["scene.preview.set two-box", "scene.preview.set wide"], "arming only, nothing taken");
  });

  // The palette's entry, which a strip of tabs left with nothing to act on:
  // a tab is not a selection, so the row read as unavailable and choosing it
  // did nothing at all.
  test("the palette's Rename a scene takes the scene in hand when none is selected", () => {
    panel.setView("tabs");
    panel.selection.clear();
    setFocusedScene("two-box");
    const cmd = panel.commands().find((c) => c.id === "scenes.rename");
    ok(!cmd.enabled, "the row must not be offered as unavailable: it finds a scene for itself");
    eq(panel.renameTarget(), "two-box", "the scene the operator says they are working on");
    cmd.run();
    eq(panel.view, "tiles", "the name is edited on a tile, so the tabs give way to tiles");
    ok(panel.tiles.get("two-box").name.isContentEditable, "the name is not editable");
    eq(panel.selected(), ["two-box"], "and it is selected, so F2 means the same thing next time");
    panel.tiles.get("two-box").name.blur();
  });

  test("with nothing selected and nothing in hand it falls back to the scene on air", () => {
    panel.selection.clear();
    setFocusedScene(null);
    store.patch({ scene: "Wide" });
    eq(panel.renameTarget(), "wide", "the core names the scene on air, and that name is a scene");
  });

  // The core names the programme's scene by the name it had when it was taken
  // and never revises it, so everything that reads that name has to resolve it
  // to an id once and follow the document after that.
  test("a rename does not lose the scene on air", () => {
    store.patch({ scene: "Wide" });
    eq(panel.scenes.live(), "wide");
    summaries[0].name = "tb-one";
    eq(store.state.scene, "Wide", "the core still says the old name, which is the whole problem");
    eq(panel.scenes.live(), "wide", "and it is still the same scene");
    panel.paintTally();
    ok(panel.tiles.get("wide").node.classList.contains("program"), "the red frame fell off the renamed scene");
    summaries[0].name = "Wide";
  });

  test("the buttons on a tile say which scene they act on, after a rename too", () => {
    summaries[0].name = "tb-one";
    panel.render();
    const tile = panel.tiles.get("wide");
    eq(tile.name.textContent, "tb-one");
    eq(tile.node.querySelector("button.scene-add-source").title, "Add sources to tb-one");
    eq(tile.node.querySelector("button.scene-edit").getAttribute("aria-label"), "Edit the layout of tb-one in the composer");
    ok(!/[Rr]ename/.test(tile.node.querySelector("button.scene-edit").title), "the pencil must not read as rename");
    summaries[0].name = "Wide";
    panel.render();
  });

  test("a double click on the name renames, and anywhere else on the tile opens the composer", () => {
    const opened = [];
    panel.open = (id) => opened.push(id);
    const tile = panel.tiles.get("wide");
    tile.name.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    ok(tile.name.isContentEditable, "a double click on the name has to start the rename");
    eq(opened, [], "and it must not also open the composer");
    tile.name.blur();
    tile.face.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    eq(opened, ["wide"], "the rest of the tile still opens the composer");
  });

  // Escape out of a rename, and the blur that follows it, used to commit twice
  // and write the old name back over a rename that had already landed. The
  // guard is `done` in `beginRename`; this page cannot drive it, because a
  // keydown dispatched at the editable name here never reaches its listener,
  // so that one is checked by hand in a browser.

  panel.remove();
  setFocusedScene(null);
}

// ---------------------------------------------------------------- keymap

test("a chord is spelled the way the map spells it", () => {
  // The map writes Ctrl and means the platform's own accelerator, so the event
  // this is given has to be the one that platform actually produces: Cmd on a
  // Mac, Ctrl everywhere else. Asserting a ctrlKey event spells "Ctrl+K" fails
  // on macOS, where Ctrl+K is a different chord from the one in the map.
  const accelKey = IS_MAC ? { metaKey: true, ctrlKey: false } : { ctrlKey: true, metaKey: false };
  eq(chordOf(Object.assign({ key: "k", altKey: false, shiftKey: false }, accelKey)), "Ctrl+K");
  eq(chordOf({ key: "F2", ctrlKey: false, metaKey: false, altKey: false, shiftKey: false }), "F2");
  eq(chordOf({ key: "1", ctrlKey: false, metaKey: false, altKey: false, shiftKey: false }), "1");
});

test("the map is commands, never indices into a source list", () => {
  for (const value of Object.values(DEFAULT_MAP)) ok(typeof value === "string" && value.includes("."), `${value} is a command id`);
  for (let n = 1; n <= 9; n += 1) eq(DEFAULT_MAP[String(n)], "tray.take-slot", `the key ${n}`);
  eq(DEFAULT_MAP["0"], "program.black");
});

// ---------------------------------------------------------------- kinds

test("a URL is guessed the way the server guesses it", () => {
  eq(kindOfUri("rtmp://a/b"), "stream");
  eq(kindOfUri("exec:ffmpeg -i x"), "exec");
  eq(kindOfUri("/srv/media/a.mp4"), "file");
  eq(kindOfUri("https://example.org/lyrics"), "page");
  eq(kindOfUri("web+https://example.org"), "page");
});

// ---------------------------------------------------------------- registry

test("a panel id becomes a legible custom element name", () => {
  eq(tagFor("ndi/senders"), "gmx-ndi-senders");
  eq(tagFor("core/header"), "gmx-core-header");
  eq(tagFor("gmx-thing"), "gmx-thing");
});

// ---------------------------------------------------------------- layout

test("a layout keeps every slot and refuses anything it does not know", () => {
  const l = layout.place(layout.defaultLayout(), "sidebar", "ndi/senders");
  ok(l.sidebar.includes("ndi/senders"));
  for (const slot of layout.SLOTS) ok(Array.isArray(l[slot]), `${slot} is a list`);
  const gone = layout.remove(l, "ndi/senders");
  ok(!gone.sidebar.includes("ndi/senders"));
});

// ------------------------------------------------- the legacy adapter

// The adapter is the thing that lets this page work against the mixer people
// are running today, so it is worth a test even though it is temporary. A
// stubbed fetch and a stubbed socket stand in for the server.

async function legacySuite() {
  const { LegacyTransport } = await import("../client/transport-legacy.js");
  const STATUS = {
    program: "cam1",
    sources: [{ id: "cam1", name: "Cam 1", uri: "rtmp://x/1", state: "live" }],
    outputs: [],
    multiview: { enabled: true, cols: 2, rows: 1, cells: [{ index: 0, source: "cam1", x: 0, y: 0, w: 4, h: 3 }] },
  };
  const calls = [];
  const realFetch = window.fetch;
  const realSocket = window.WebSocket;
  let socket = null;
  window.fetch = async (url, init = {}) => {
    const path = new URL(url, location.origin).pathname;
    calls.push([init.method || "GET", path, init.body ? JSON.parse(init.body) : null]);
    if (path === "/api/status") return { ok: true, status: 200, text: async () => JSON.stringify(STATUS) };
    if (path === "/api/sources/cam9/audio") return { ok: false, status: 404, text: async () => '{"error":"no such source cam9"}' };
    return { ok: true, status: 200, text: async () => "" };
  };
  window.WebSocket = class {
    constructor(url) {
      this.url = url;
      socket = this;
      setTimeout(() => this.onopen && this.onopen(), 0);
    }
    close() {}
  };

  const events = [];
  const transport = new LegacyTransport({
    base: location.origin,
    token: "abc",
    hooks: { onOpen() {}, onClose() {}, onEvent: (n, p) => events.push([n, p]), onFrame: () => events.push(["frame"]) },
  });
  transport.open();
  await new Promise((r) => setTimeout(r, 30));

  test("the legacy status poll becomes a snapshot, a layout and a flush", () => {
    const names = events.map((e) => e[0]);
    ok(names.includes("snapshot"), names.join(","));
    ok(names.includes("multiview.layout"));
    ok(names.includes("flush"));
  });
  test("the token rides in the socket query, because a header cannot", () => {
    ok(socket.url.includes("token=abc"), socket.url);
  });

  events.length = 0;
  socket.onmessage({ data: JSON.stringify({ type: "took", source: "cam2", at_running_time_ms: 9 }) });
  test("took becomes program.took and is flushed", () => {
    eq(events.map((e) => e[0]), ["program.took", "flush"]);
    eq(events[0][1].source, "cam2");
  });

  events.length = 0;
  socket.onmessage({ data: JSON.stringify({ type: "source_audio_level", source: "cam1", peak_db: [-12] }) });
  socket.onmessage({ data: JSON.stringify({ type: "audio_level", peak_db: [-6] }) });
  test("both old level events become one meters event each", () => {
    eq(events.filter((e) => e[0] === "meters").map((e) => e[1]), [{ sources: { cam1: [-12] } }, { program: [-6] }]);
  });

  events.length = 0;
  socket.onmessage({ data: new Uint8Array([0xff, 0xd8, 1]).buffer });
  test("a bare JPEG is wrapped so the painter sees one shape", () => {
    eq(events.filter((e) => e[0] === "frame").length, 1);
  });
  await transport.subscribe({ ext: {} });
  events.length = 0;
  socket.onmessage({ data: new Uint8Array([0xff, 0xd8, 1]).buffer });
  test("with nothing wanting pictures the frames are dropped before the decode", () => {
    eq(events.filter((e) => e[0] === "frame").length, 0);
  });

  calls.length = 0;
  await transport.call("source.audio.set", { source: "cam1", media: [null, 0.5] });
  test("only the moved audio channel is sent, and the array stays sparse", () => {
    eq(calls[0][1], "/api/sources/cam1/audio");
    eq(calls[0][2].media, [null, 0.5]);
  });

  let thrown = null;
  try {
    await transport.call("source.set", { source: "cam1", name: "Wide" });
  } catch (e) {
    thrown = e;
  }
  test("source.set answers method not found, so the tray keeps the name locally", () => {
    eq(thrown.code, CODES.NO_METHOD);
    ok(thrown.message.includes("/rpc"), thrown.message);
  });

  thrown = null;
  try {
    await transport.call("source.audio.set", { source: "cam9", gain: 1 });
  } catch (e) {
    thrown = e;
  }
  test("a 404 keeps the server's own sentence rather than inventing one", () => {
    eq(thrown.code, CODES.NOT_FOUND);
    eq(thrown.message, "no such source cam9");
  });

  transport.close();
  window.fetch = realFetch;
  window.WebSocket = realSocket;
}

// ------------------------------------------------------- the welcome panel

test("every welcome tile is an inline SVG under two kilobytes", () => {
  const ids = Object.keys(ART);
  eq(ids, ["church", "classroom", "esports", "empty", "obs"], "the five choices");
  for (const id of ids) {
    ok(ART[id].startsWith("<svg"), `${id} is not an svg`);
    ok(ART[id].length < 2048, `${id} is ${ART[id].length} bytes, over the budget`);
    ok(!/https?:/.test(ART[id]), `${id} fetches something from outside the page`);
  }
});

async function welcomeSuite() {
  const calls = [];
  const client = {
    state: { sources: [] },
    on: () => () => {},
    call: async (method, params) => {
      calls.push([method, params]);
      if (method === "core.info") return { version: "test", ui: null };
      return {
        dry_run: false,
        plan: { steps: ["One.", "Two.", "Three."], plugins: [{ name: "camera", installed: false }] },
        needs_restart: [],
      };
    },
  };
  const panel = new WelcomePanel();
  panel.setClient(client);
  panel.connectedCallback();
  for (let i = 0; i < 20; i += 1) await new Promise((r) => setTimeout(r, 10));

  test("the welcome tiles do not open by themselves, even on a core with no sources", () => {
    ok(!panel.dialog, "they opened unasked");
  });

  showWelcomeAgain();
  for (let i = 0; i < 100 && !panel.dialog; i += 1) await new Promise((r) => setTimeout(r, 10));

  test("Settings' Show the welcome tiles again opens them", () => {
    ok(panel.dialog, "nothing opened");
    const tiles = panel.dialog.el.querySelectorAll(".welcome-tile");
    eq(tiles.length, 5, "five tiles");
  });

  const first = panel.dialog && panel.dialog.el.querySelector(".welcome-tile");
  if (first) first.click();
  for (let i = 0; i < 100 && !calls.some((c) => c[0] === "preset.apply"); i += 1) {
    await new Promise((r) => setTimeout(r, 10));
  }

  test("picking a tile applies that preset over the protocol", () => {
    const applied = calls.find((c) => c[0] === "preset.apply");
    ok(applied, "preset.apply was never called");
    eq(applied[1], { name: "church" }, "the preset it asked for");
  });
  panel.close();
}

// ------------------------------------------------- the outputs' own numbers

/** What a panel gets when it reads the destinations back off the core. */
async function outputNumbersSuite() {
  const asked = [];
  const client = new Client(
    {
      name: "test",
      subscribe: () => Promise.resolve({}),
      call: (method) => {
        asked.push(method);
        return Promise.resolve([{ id: "rec", type: "record/output", bytes_muxed: 2516582 }]);
      },
    },
    new Store()
  );
  let painted = 0;
  client.store.subscribe(() => {
    painted += 1;
  });
  const list = await client.refreshOutputs();

  test("reading the outputs back puts them in the store and paints once", () => {
    eq(asked, ["output.list"], "it asked for something else");
    eq(client.state.outputs[0].bytes_muxed, 2516582);
    eq(list.length, 1, "the list is handed back as well");
    eq(painted, 1, "one read must be one repaint");
  });

  // `/rpc` answers with the array itself and the legacy adapter wraps it.
  const old = new Client(
    {
      name: "legacy",
      subscribe: () => Promise.resolve({}),
      call: () => Promise.resolve({ outputs: [{ id: "rec", bytes_muxed: 9017754 }] }),
    },
    new Store()
  );
  await old.refreshOutputs();
  test("the legacy adapter's wrapper is read as the same list", () => {
    eq(old.state.outputs[0].bytes_muxed, 9017754);
  });

  const odd = new Client(
    { name: "odd", subscribe: () => Promise.resolve({}), call: () => Promise.resolve({ error: "no" }) },
    new Store()
  );
  const nothing = await odd.refreshOutputs();
  test("an answer that is not a list leaves the rows as they were", () => {
    eq(nothing, null);
    eq(odd.state.outputs, []);
  });
}

// ------------------------------------------------------- the number keys

/**
 * 1 to 9 count the scenes, and count the inputs only when there are none.
 *
 * Driven through the tray's own `takeSlot`, DOM lookup and all, because the
 * lookup is the part that decides which of the two lists a number means.
 */
async function numberKeySuite() {
  window.godwinmixPanels = window.godwinmixPanels || [];
  const { default: SourcesPanel } = await import("../panels/sources/panel.js");

  const taken = [];
  const tray = {
    order: () => ["cam1", "cam2", "cam3"],
    activate: (id) => taken.push(["input", id]),
    scenesPanel: SourcesPanel.prototype.scenesPanel,
    takeSlot: SourcesPanel.prototype.takeSlot,
  };

  test("with no scenes panel on the page a number is an input", () => {
    taken.length = 0;
    tray.takeSlot(2);
    eq(taken, [["input", "cam2"]]);
  });

  const node = document.createElement("gmx-scenes");
  // The real element would build itself on append and it has no client here.
  node.built = true;
  node.choose = (id) => taken.push(["scene", id]);
  node.scenes = { supported: true, scenes: () => [] };
  document.body.appendChild(node);

  test("a core with no scene server leaves the numbers on the inputs", () => {
    taken.length = 0;
    node.scenes = { supported: false, scenes: () => [{ id: "s1" }] };
    tray.takeSlot(1);
    eq(taken, [["input", "cam1"]]);
  });

  test("an empty collection leaves the numbers on the inputs", () => {
    taken.length = 0;
    node.scenes = { supported: true, scenes: () => [] };
    tray.takeSlot(3);
    eq(taken, [["input", "cam3"]]);
  });

  test("with scenes in the collection a number is a scene", () => {
    taken.length = 0;
    node.scenes = { supported: true, scenes: () => [{ id: "wide" }, { id: "two-box" }] };
    tray.takeSlot(2);
    eq(taken, [["scene", "two-box"]]);
  });

  test("a number past the end of the scenes does nothing at all", () => {
    taken.length = 0;
    node.scenes = { supported: true, scenes: () => [{ id: "wide" }] };
    tray.takeSlot(9);
    eq(taken, [], "it must not fall through to the ninth input");
  });

  Element.prototype.remove.call(node); // as above: the panel's remove(ids) is not this
}

// ------------------------------------------------------------- the kits

/**
 * The browser kit against the fixtures it generated.
 *
 * The TypeScript and Python ports replay this same file in their own test
 * runs. Replaying it here as well means a change to `ui/kits` that moves the
 * behaviour fails in the browser first, where it was made, rather than in
 * somebody else's language an hour later.
 */
async function kitSuite() {
  let fixtures;
  try {
    const res = await fetch("./fixtures.json");
    if (!res.ok) throw new Error(`fixtures.json answered ${res.status}`);
    fixtures = await res.json();
  } catch (e) {
    line("ok", `skipped the kit fixtures: ${e.message}`);
    return;
  }

  const r2 = (v) => (typeof v === "number" ? Math.round(v * 100) / 100 : v);
  const round = (v) => {
    if (Array.isArray(v)) return v.map(round);
    if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, round(x)]));
    return r2(v);
  };

  for (const c of fixtures.mirror) {
    test(`mirror: ${c.name}`, () => {
      const mirror = new SceneMirror({ clientId: c.clientId });
      const steps = [];
      for (const step of c.steps) {
        if (step.view) {
          mirror.applyView(step.view);
          steps.push({ kind: "view" });
        } else {
          const r = mirror.applyPatch(step.patch);
          steps.push({ kind: "patch", applied: r.applied, echo: r.echo, gap: r.gap, seq: r.seq });
        }
      }
      eq(steps, c.out.steps, "the step by step answers");
      eq(mirror.seq, c.out.seq, "the sequence number");
      eq(mirror.unknown, c.out.unknown, "unknown record kinds");
      eq(mirror.scenes().map((x) => x.id), c.out.scenes, "the scenes");
    });
  }

  for (const c of fixtures.predict) {
    test(`predict: ${c.name}`, () => {
      const p = new Prediction();
      const seqs = [];
      const settled = [];
      for (const [op, a, b] of c.ops) {
        if (op === "predict") seqs.push(p.predict(a, b));
        else settled.push(p.settle(a));
      }
      eq(seqs, c.out.seqs, "the numbers handed out");
      eq(settled, c.out.settled, "what each settle let go of");
      eq(p.acked, c.out.acked, "the last number the core applied");
      eq([...p.pending.keys()].sort(), c.out.pending, "what is still in flight");
      for (const [item, server] of Object.entries(c.resolve || {})) {
        eq(p.resolve(item, server), c.out.resolved[item], `what ${item} draws`);
      }
      eq((c.accepts || []).map(([item, echo]) => p.accepts(item, echo)), c.out.accepted, "which echoes are drawn");
    });
  }

  for (const c of fixtures.merge) {
    test(`merge: ${c.name}`, () => eq(mergeProps(c.base, c.next), c.out));
  }

  for (const c of fixtures.gizmos) {
    test(`gizmos: ${c.name}`, () => {
      const got = gizmosFor(c.designer).map((g) => ({ kind: g.kind, action: g.action, target: g.target, anchor: g.anchor }));
      eq(got, c.out);
    });
  }

  for (const c of fixtures.handles) {
    test(`handles: ${c.name}`, () => {
      const got = handlesFor(c.box, gizmosFor(c.designer)).map((h) => ({
        kind: h.kind,
        action: h.action,
        x: r2(h.x),
        y: r2(h.y),
        dir: h.dir,
        cursor: h.cursor,
      }));
      eq(got, c.out);
    });
  }

  for (const c of fixtures.drag) {
    test(`drag: ${c.name}`, () => {
      const got = applyDrag(c.handle, c.start, c.dx, c.dy, c.mods);
      eq({ props: round(got.props), box: got.box ? round(got.box) : null }, c.out);
    });
  }

  for (const c of fixtures.snap) {
    test(`snap: ${c.name}`, () => {
      const d = snapDelta(c.box, snapTargets(c.targets), c.opts);
      eq(
        { dx: r2(d.dx), dy: r2(d.dy), guides: d.guides.map((g) => ({ axis: g.axis, at: r2(g.at), span: g.span.map(r2) })) },
        c.out
      );
    });
  }

  for (const c of fixtures.safe) {
    test(`safe areas at ${c.canvas.width}x${c.canvas.height}`, () => eq(round(safeAreas(c.canvas)), c.out));
  }

  for (const c of fixtures.schema) {
    test(`schema: ${c.name}`, () => {
      const form = describeForm(c.schema, c.value);
      eq(form.groups, c.out.groups, "the groups");
      eq(
        form.fields.map((f) => ({
          name: f.name,
          kind: f.kind,
          group: f.group,
          required: f.required,
          visible: f.visible,
          unit: f.unit === undefined ? null : f.unit,
          value: f.value === undefined ? null : f.value,
          choices: f.choices ? f.choices.map((x) => x.value) : null,
        })),
        c.out.fields,
        "the fields"
      );
    });
  }

  for (const c of fixtures.read) {
    test(`read: ${c.name}`, () => {
      const form = describeForm(c.schema, c.value);
      const values = Object.assign({}, valuesOf(form), c.values);
      eq(readForm(form, values, new Set(c.touched)), c.out.read, "what the form sends");
      eq(missing(form, values), c.out.missing, "what is required and empty");
    });
  }

  for (const c of fixtures.uiSchema) {
    test(`ui schema: ${c.name}`, () => {
      const form = describeForm(c.schema, c.value);
      const layoutTree = applyRules(layoutFor(form, c.ui), valuesOf(form));
      eq(
        controlsOf(layoutTree).map((n) => ({
          field: n.field.name,
          control: n.control,
          visible: n.visible !== false,
          enabled: n.enabled !== false,
        })),
        c.out.controls
      );
    });
  }

  test("every fixture section is replayed here", () => {
    const sections = Object.keys(fixtures).filter((k) => k !== "note");
    eq(sections.sort(), ["drag", "gizmos", "handles", "merge", "mirror", "predict", "read", "safe", "schema", "snap", "uiSchema"]);
  });
}


// ------------------------------------- a plugin with a schema and no code

/**
 * 07 Phase 3: "a plugin that ships only a data schema and a `designer` block
 * gets an inspector and handles in the web designer and the Tkinter example
 * with no HTML in the plugin".
 *
 * The fixture is `tests/fixtures/designer/lower-third.json`, which is what
 * `plugin.describe` answers for such a plugin. The Python suite reads the same
 * file against the same kits, so the acceptance is one file and two toolkits.
 */
async function designerFixtureSuite() {
  let fixture;
  try {
    const res = await fetch("./designer-fixture.json");
    if (!res.ok) throw new Error(`answered ${res.status}`);
    fixture = await res.json();
  } catch (e) {
    line("ok", `skipped the designer fixture: ${e.message}`);
    return;
  }

  const asked = [];
  const client = {
    call: async (method, params) => {
      asked.push(method);
      if (method === "plugin.list") return { plugins: [fixture.plugin] };
      if (method === "plugin.describe") return fixture.describe;
      throw new RpcError(CODES.NO_METHOD, `no ${method} here`, {});
    },
  };

  const { Catalogue } = await import("../panels/composer/catalogue.js");
  const catalogue = new Catalogue(client);
  await catalogue.load();
  const type = catalogue.typeOf(fixture.record);

  test("the composer finds the plugin behind an item from plugin.list and plugin.describe", () => {
    ok(type, "the item's type was not resolved");
    eq(type.plugin, "lower-third");
    ok(type.schema && type.schema.properties, "no schema came back");
    ok(!type.designer.editor, "this fixture ships no editor, which is the point of it");
  });

  const gizmos = gizmosFor(type.designer);
  test("its handles come from its designer block, with the cage added for it", () => {
    eq(gizmos.map((g) => g.kind), fixture.expect.gizmo_kinds);
  });

  const handles = handlesFor(fixture.box, gizmos);
  test("the handles land on the item's own box", () => {
    const corners = handles.filter((h) => h.kind === "corner").map((h) => [h.x, h.y]);
    const box = fixture.box;
    ok(corners.some(([x, y]) => x === box.x && y === box.y), "no handle on the top left");
    ok(
      corners.some(([x, y]) => x === box.x + box.width && y === box.y + box.height),
      "no handle on the bottom right"
    );
    const rotate = handles.find((h) => h.kind === "rotate");
    ok(rotate && rotate.y < box.y, "the rotation handle is not above the item");
  });

  const { editorFor } = await import("../kits/schema/index.js");
  const editor = await editorFor({
    plugin: "lower-third",
    designer: type.designer,
    schema: type.schema,
    value: fixture.record.content.params,
  });

  test("it gets an inspector generated from its data schema", () => {
    eq(editor.mode, fixture.expect.editor_mode, "which link of the fallback chain");
    ok(editor.why.includes("data schema"), editor.why);
  });

  test("every property in the schema has a control, and the plugin wrote no HTML", () => {
    const controls = editor.el.querySelectorAll("input, select, textarea");
    ok(controls.length >= fixture.expect.controls.length, `only ${controls.length} controls`);
    const text = editor.el.textContent;
    for (const label of ["Name", "Role", "Bar colour", "Hold", "Slide in", "Side"]) {
      ok(text.includes(label), `no control labelled ${label}`);
    }
    ok(editor.el.querySelector(".unit"), "the unit from x-gmx-unit is not shown");
    ok(editor.el.querySelector("details"), "the advanced group is not a section");
  });

  test("the values it was given are in the form, and it reads them back", () => {
    const read = editor.read();
    eq(read.name, "Jane Okonjo", "the name it was handed");
    eq(read.hold_secs, 6, "the number it was handed, as a number");
    eq(read.colour, "#2f6f4f", "the schema's own default");
  });

  test("it asked the core only what the protocol has", () => {
    eq([...new Set(asked)].sort(), ["plugin.describe", "plugin.list"]);
  });
}

// ------------------------------------------------------- against a live core

/**
 * The Phase 3 acceptance gestures, driven through the real modules against the
 * core that served this page.
 *
 * Not a mock anywhere: the panel is the panel, the commands go over `/rpc`, and
 * the drag is pointer events on the composer's own overlay. It skips itself
 * when there is no core answering, so the page still runs from a file.
 *
 *   /test/?token=<token>       run it
 *   /test/?live=0              skip it
 */
async function liveSuite() {
  const params = new URLSearchParams(location.search);
  if (params.get("live") === "0") {
    line("ok", "the live suite was switched off with ?live=0");
    return;
  }
  let client;
  try {
    client = await connect({ token: params.get("token") });
    await waitFor(() => client.state.connected, 5000, "the socket to open");
  } catch (e) {
    line("ok", `skipped the live suite: no core answering (${e.message})`);
    return;
  }

  const made = [];
  const sources = [];
  for (const [id, uri] of [["t-bars", "test://smpte"], ["t-ball", "test://ball"]]) {
    try {
      await client.call("source.add", { id, uri, name: id === "t-bars" ? "Bars" : "Ball" });
      made.push(id);
    } catch (e) {
      // Already there from an earlier run is not a failure.
      if (!/exist|conflict/i.test(e.message || "")) throw e;
    }
    sources.push(id);
  }
  await waitFor(() => sources.every((id) => client.store.source(id)), 5000, "both test sources");

  const audio = new AudioGestures(client);
  await audio.setMuted("t-bars", true);
  await waitFor(() => client.store.source("t-bars").muted, 3000, "mute status");
  await audio.setMuted("t-bars", false);
  await waitFor(() => !client.store.source("t-bars").muted, 3000, "unmute status");
  test("mute and unmute work against the real API", () => ok(!client.store.source("t-bars").muted));
  await client.call("program.take", { source: "t-bars" });
  const switchAt = performance.now();
  await client.call("program.take", { source: "t-ball" });
  test("the manual mixer accepts an immediate source switch", () => ok(performance.now() - switchAt < 1000));

  window.godwinmixPanels = window.godwinmixPanels || [];
  const { default: ScenesPanel } = await import("../panels/scenes/panel.js");
  const panel = new ScenesPanel();
  panel.setClient(client);
  // A real size, because a marquee over a zero height grid selects nothing.
  panel.style.cssText = "display:block;width:900px;height:320px";
  document.body.appendChild(panel);
  panel.connectedCallback();
  // Everything below is the tile grammar: the marquee, the tile names, F2. The
  // panel opens on the tab strip now, so ask it for the grid.
  panel.setView("tiles");
  await waitFor(() => panel.scenes.supported !== undefined && panel.scenes.summaries !== null, 5000, "scene.list");

  if (!panel.scenes.supported) {
    line("ok", "skipped the live suite: this core has no scene server");
    panel.remove();
    return;
  }

  const addCheck = await panel.scenes.add("Add source check");
  await panel.addSources(addCheck.id, [sources[0]]);
  const addedView = await client.call("scene.get", { scene: addCheck.id });
  test("dropping a source into an existing scene uses the content schema", () => {
    eq(addedView.records.filter((record) => record.kind === "item").length, 1);
  });
  const { openSceneSources } = await import("../panels/sources/chooser.js");
  const choose = await openSceneSources(client, panel.scenes, panel.scenes.summary(addCheck.id));
  [...choose.el.querySelectorAll('[role="tab"]')].find(tab => tab.textContent.includes("Existing sources")).click();
  const nextSource = client.state.sources.find(source => source.id === sources[1]);
  const { nameOf } = await import("../panels/sources/local.js");
  const addButton = choose.el.querySelector(`[aria-label="Add ${nameOf(nextSource)}"]`);
  addButton.click();
  // The item lands in the mirror before the chooser has finished its own
  // awaits and redrawn the row, so wait for the row as well.
  // A miss here is one failed check, not the end of the live suite: every
  // suite after this one used to be skipped whenever it timed out.
  await waitFor(() => panel.scenes.mirror.items(addCheck.id).length === 2 &&
    choose.el.querySelector(`[aria-label="Already in scene: ${nameOf(nextSource)}"]`), 3000, "the chooser to add an existing source").catch(() => {});
  test("the scene chooser reuses an existing source through scene.item.add", () => {
    ok(choose.el.querySelector(`[aria-label="Already in scene: ${nameOf(nextSource)}"]`),
      `the row still reads ${JSON.stringify(choose.el.querySelector(`[aria-label$="${nameOf(nextSource)}"].primary`)?.textContent)} with ${panel.scenes.mirror.items(addCheck.id).length} items in the scene`);
    eq(panel.scenes.mirror.items(addCheck.id).length, 2);
    eq(panel.scenes.summary(addCheck.id).sources.slice().sort(), sources.slice().sort());
    ok(choose.el.querySelector(`[aria-label="Already in scene: ${nameOf(nextSource)}"]`).disabled);
  });
  choose.close();
  const { default: SourcesPanel } = await import("../panels/sources/panel.js");
  const { settings: sourceSettings, setSetting: setSourceSetting } = await import("../shell/settings.js");
  const confirmBefore = sourceSettings().confirmRemove;
  setSourceSetting("confirmRemove", false);
  try {
    await SourcesPanel.prototype.remove.call({ scopedTo: () => panel.scenes.summary(addCheck.id), sceneClient: () => panel.scenes }, [sources[1]]);
  } finally { setSourceSetting("confirmRemove", confirmBefore); }
  const retainedSource = await client.call("source.get", { id: sources[1] });
  test("removing a scene source preserves the reusable mixer source", () => {
    eq(panel.scenes.mirror.items(addCheck.id).length, 1);
    eq(panel.scenes.summary(addCheck.id).sources, [sources[0]]);
    eq(retainedSource.id, sources[1]);
  });
  await panel.scenes.remove(addCheck.id);

  // A page that reconnects hears what is armed from the core, not from what
  // it held before. After a restart one named the old scene over an empty
  // Preview, because the snapshot has no field for it.
  const armCheck = await panel.scenes.add("Armed check");
  await panel.addSources(armCheck.id, [sources[0]]);
  await client.call("scene.preview.set", { scene: armCheck.id });
  client.store.patch({ preview: "a scene from before the restart" });
  client.resubscribe();
  await waitFor(() => client.state.preview === "Armed check", 4000, "the armed scene after a subscribe").catch(() => {});
  test("a subscribe says what is armed, so a stale name is replaced", () => eq(client.state.preview, "Armed check"));
  await client.call("scene.preview.set", {});
  client.store.patch({ preview: "Armed check" });
  client.resubscribe();
  await waitFor(() => client.state.preview === null, 4000, "nothing armed after a subscribe").catch(() => {});
  test("and says nothing is armed when nothing is", () => eq(client.state.preview, null));
  // A one item scene names its source as well, and the scene is what was taken.
  await client.call("program.take", { scene: armCheck.id });
  const onAir = await client.call("program.get", {});
  await waitFor(() => client.state.scene === "Armed check", 3000, "the take of a one item scene").catch(() => {});
  test("a one item scene on air is named by the scene, in program.get and on the page", () => {
    eq(onAir.on_air, "Armed check");
    eq(programLabel(client.state), "Armed check");
  });
  await client.call("program.take", { source: "t-ball" });
  await client.call("scene.preview.set", {});
  await panel.scenes.remove(armCheck.id);

  const before = panel.scenes.scenes().length;

  // --- two tiles dragged onto empty space make a two box scene --------------

  window.dispatchEvent(
    new CustomEvent("gmx:tiles-dropped", {
      detail: { ids: sources, target: "scenes:empty", from: "sources", copy: false },
    })
  );
  await waitFor(() => panel.scenes.scenes().length > before, 8000, "the new scene");
  // The list changes first and the panel repaints a tick later, on the kit's
  // own settle timer, so wait for the tiles as well as for the summaries.
  await waitFor(() => panel.tiles.size === panel.scenes.scenes().length, 8000, "the tiles to catch up");
  const scene = panel.scenes.scenes()[panel.scenes.scenes().length - 1];
  const view = panel.scenes.view(scene.id);

  test("dragging two inputs onto empty space makes a scene with no dialog", () => {
    eq(scene.items, 2, "two items");
    ok(view && view.geometry.length === 2, "the answer carried the flattened geometry");
  });

  test("the scene the count chose is a two box", () => {
    const [a, b] = view.geometry;
    const canvas = view.canvas;
    near(a.width, b.width, 2, "the two boxes are the same width");
    near(a.y, b.y, 2, "they sit at the same height");
    ok(Math.abs(a.x - b.x) > canvas.width / 4, "they are side by side, not stacked");
    // The layout leaves a gap and margins, which is why this is a fraction and
    // not an equality: 0.02 of the canvas three times over, by default.
    const covered = (a.width + b.width) / canvas.width;
    ok(covered > 0.9 && covered <= 1, `the two boxes cover ${(covered * 100).toFixed(1)}% of the width`);
  });

  test("a tile appeared for it, with its name on it", () => {
    const tile = panel.tiles.get(scene.id);
    ok(tile, "no tile");
    eq(tile.name.textContent, scene.name, "the tile's name");
  });

  // --- F2, then a colour ---------------------------------------------------

  const renamed = "Wide and guest";
  panel.beginRename(scene.id);
  const tile = panel.tiles.get(scene.id);
  tile.name.textContent = renamed;
  tile.name.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  await waitFor(() => (panel.scenes.summary(scene.id) || {}).name === renamed, 5000, "the rename to land");

  const fresh = await client.call("scene.get", { scene: scene.id });
  test("F2 renames the scene on the document, not on this device", () => {
    eq(fresh.name, renamed, "the core's own copy of the name");
  });

  await panel.setColour([scene.id], "#2f6f4f");
  await waitFor(() => (panel.scenes.summary(scene.id) || {}).color === "#2f6f4f", 5000, "the colour");
  test("a colour from the menu is on the document too", () => {
    eq(panel.scenes.summary(scene.id).color, "#2f6f4f");
  });

  // --- a sweep over the tiles ----------------------------------------------

  const grid = panel.grid;
  const box = grid.getBoundingClientRect();
  sweep(grid, box.left + 2, box.top + 2, box.right - 2, box.bottom - 2);
  test("a sweep over empty space selects every tile it touches", () => {
    ok(panel.selection.size >= 1, `the sweep selected ${panel.selection.size} tiles`);
  });

  // --- on air --------------------------------------------------------------

  // A tap takes in the plain layout. A new browser starts in Studio mode,
  // where the same tap arms the scene for Take instead, so the take is asked
  // for with Studio mode off and the choice put back after.
  const { settings: tabSettings, setSetting: setTabSetting } = await import("../shell/settings.js");
  const studioWas = tabSettings().producer;
  setTabSetting("producer", false);
  const tookAt = performance.now();
  let took = null;
  const offTook = client.on("event", (e) => {
    if (e.name === "program.took") took = e.params;
  });
  try {
    await panel.activate(scene.id);
    await waitFor(() => took, 5000, "event/program.took");
  } finally {
    offTook();
    setTabSetting("producer", studioWas);
  }
  test("tapping a scene tile puts it on air", () => {
    ok(took.scene === scene.id || took.scene === renamed, `the take names the scene: ${JSON.stringify(took)}`);
  });
  line("ok", `take to event/program.took: ${(performance.now() - tookAt).toFixed(1)} ms`);

  // --- copy a layout onto another scene ------------------------------------

  const more = await import("../panels/scenes/more.js");
  await more.duplicate(panel, [scene.id]);
  await waitFor(() => panel.scenes.scenes().length > before + 1, 8000, "the duplicate");
  const copy = panel.scenes.scenes().find((s) => s.id !== scene.id && s.name.includes(renamed.slice(0, 6)));

  const first = view.geometry[0].item;
  await panel.scenes.itemSet(scene.id, first, { transform: { position: { x: 240, y: 180 }, frame: { w: 480, h: 270 } } }, { duration_ms: 0 });
  await more.copyLayout(panel, scene.id);
  await more.pasteLayout(panel, [copy.id]);
  const pasted = await client.call("scene.get", { scene: copy.id });

  test("pasting a layout moves the matching items and leaves the rest alone", () => {
    const moved = pasted.geometry.find((g) => Math.abs(g.x - 240) < 2 && Math.abs(g.y - 180) < 2);
    ok(moved, `nothing landed where the layout says: ${JSON.stringify(pasted.geometry.map((g) => [g.x, g.y]))}`);
    eq(pasted.geometry.length, 2, "the other item is still there");
  });

  // --- the composer, and a drag at input rate ------------------------------

  await panel.open(scene.id);
  const composer = document.querySelector(".composer");
  test("a double tap opens the composer on a draft, off air", () => {
    ok(composer, "no composer dialog");
  });
  const live = panel.composer;
  ok(live, "the panel kept no handle on the composer it opened");
  await waitFor(() => live.canvas && live.canvas.entries().length === 2, 5000, "the composer's items");

  const item = live.canvas.entries()[0];
  live.canvas.setSelection([item.id]);
  const rect = live.canvas.overlay.getBoundingClientRect();
  const centre = live.canvas.viewport.toSurface(item.box.x + item.box.width / 2, item.box.y + item.box.height / 2);
  const startX = rect.left + centre.x;
  const startY = rect.top + centre.y;

  const wasX = item.box.x;
  // Four drags, out and back twice, for forty eight samples. With the twelve
  // of one drag the 95th percentile is the worst sample, and one late echo on
  // a busy machine failed a run that had nothing wrong with it.
  for (let pass = 0; pass < 4; pass += 1) {
    const back = pass % 2 === 1;
    const at = (i) => [startX + (back ? 72 - i * 6 : i * 6), startY + (back ? 24 - i * 2 : i * 2)];
    point(live.canvas.overlay, "pointerdown", ...at(0));
    const steps = pass === 3 ? 11 : 12;
    for (let i = 1; i <= steps; i += 1) point(live.canvas.overlay, "pointermove", ...at(i));
    point(live.canvas.overlay, "pointerup", ...at(steps));
    await waitFor(() => !live.canvas.prediction.busy, 5000, "the core to catch up with the drag");
  }

  test("a drag moves the item, locally first and in the core after", () => {
    const now = live.canvas.boxes.get(item.id);
    ok(now.x !== wasX, `the item did not move (was ${wasX}, is ${now.x})`);
  });

  const redraw = live.canvas.timings.stats("redraw");
  const echo = live.canvas.timings.stats("echo");
  for (const row of live.canvas.report()) line("ok", `drag timing, ${row}`);
  test("a drag redraws locally within 16 ms", () => {
    ok(redraw && redraw.p95 < 16, `p95 redraw was ${redraw ? redraw.p95.toFixed(2) : "not measured"} ms`);
  });
  // The 25 ms at the 95th percentile is for the core people run, an
  // optimised build. dev/ui-tests.sh builds a debug core unless given
  // --release and says which in the address. Unoptimised, the same drag
  // measured p50 9 to 15 ms and p95 14 to 43 ms on an 8 thread Linux machine
  // shared with other builds, so a debug core is held at the median instead.
  // That still fails a reply that waits on the network, as every one did at
  // 45 ms while the control socket had Nagle on.
  const debugCore = new URLSearchParams(location.search).get("build") === "debug";
  const [at, which] = debugCore ? [echo && echo.p50, "p50"] : [echo && echo.p95, "p95"];
  test(`the core's echo arrives under 25 ms on this host, at ${which} for ${debugCore ? "a debug" : "an optimised"} core`, () => {
    ok(echo && at < 25, `${which} echo was ${echo ? at.toFixed(2) : "not measured"} ms`);
  });

  // --- Apply, then undo ----------------------------------------------------

  await live.apply();
  const applied = await client.call("scene.get", { scene: scene.id });
  test("Apply writes the draft back to the scene", () => {
    ok(applied.geometry.some((g) => Math.abs(g.x - wasX) > 1), "the move reached the scene");
  });

  // --- Delete, with the undo the toast offers ------------------------------

  const count = panel.scenes.scenes().length;
  await panel.remove([copy.id]);
  await waitFor(() => panel.scenes.scenes().length === count - 1, 8000, "the scene to go");
  test("Delete removes a scene", () => {
    eq(panel.scenes.summary(copy.id), null, "it is gone");
  });

  await shell.undo.undo();
  await panel.scenes.refresh();
  test("Ctrl+Z is the core's own history, so the scene comes back", () => {
    ok(panel.scenes.scenes().length === count, `there are ${panel.scenes.scenes().length} scenes, expected ${count}`);
  });

  // --- tidy up -------------------------------------------------------------

  for (const id of panel.scenes.scenes().filter((s) => s.name.includes(renamed.slice(0, 6))).map((s) => s.id)) {
    await client.call("scene.remove", { scene: id }).catch(() => {});
  }
  for (const id of made) await client.call("source.remove", { id }).catch(() => {});
  panel.remove();
  client.close();
}

/** A synthetic pointer event that the page's own handlers cannot tell apart. */
function point(node, type, x, y) {
  node.dispatchEvent(
    new PointerEvent(type, { clientX: x, clientY: y, pointerId: 1, isPrimary: true, button: 0, buttons: type === "pointerup" ? 0 : 1, bubbles: true })
  );
}

/** Press on empty space, drag, release: the marquee. */
function sweep(node, x0, y0, x1, y1) {
  point(node, "pointerdown", x0, y0);
  point(node, "pointermove", x0 + 8, y0 + 8);
  point(node, "pointermove", x1, y1);
  point(node, "pointerup", x1, y1);
}

/** Wait for something to become true, or say what it was waiting for. */
function waitFor(predicate, ms, what) {
  const started = Date.now();
  return new Promise((resolve, reject) => {
    const tick = () => {
      let done = false;
      try {
        done = predicate();
      } catch {
        done = false;
      }
      if (done) return resolve(true);
      if (Date.now() - started > ms) return reject(new Error(`timed out after ${ms} ms waiting for ${what || "something"}`));
      setTimeout(tick, 25);
    };
    tick();
  });
}

// ---------------------------------------------------------------- summary

function summarise() {
  const summary = `${passed} passed, ${failed} failed`;
  line(failed ? "fail" : "ok", summary);
  document.title = (failed ? "FAIL " : "ok ") + summary;
  if (out) out.dataset.result = failed ? "fail" : "pass";
  console.log(failed ? `FAILED: ${summary}` : `ALL PASSED: ${summary}`);
}

tileLevelTests(test, eq, ok)
  .catch((e) => {
    failed += 1;
    line("fail", "the tile level suite threw: " + e.message);
    console.error(e);
  })
  .then(legacySuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the legacy suite threw: " + e.message);
    console.error(e);
  })
  .then(() => studioTests(test, eq, ok))
  .then(() => programmeOutputTests(test, eq, ok))
  .then(() => monitorPaintTests(test, eq, ok))
  .then(() => transitionTests(test, eq, ok))
  .then(() => studioNextTests(test, eq, ok))
  .then(() => sceneFixTests(test, eq, ok))
  .then(() => sceneFixLoadTests(test, eq, ok))
  .then(() => scenePictureTests(test, eq, ok))
  .then(() => greenScreenTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the scene fix suite threw: " + e.message);
    console.error(e);
  })
  .then(welcomeSuite)
  .then(() => welcomeStepTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the welcome suite threw: " + e.message);
    console.error(e);
  })
  .then(() => channelTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the channels suite threw: " + e.message);
    console.error(e);
  })
  .then(() => liveboxTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the Livebox suite threw: " + e.message);
    console.error(e);
  })
  .then(() => watchWayTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the watch page ways suite threw: " + e.message);
    console.error(e);
  })
  .then(() => renditionTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the renditions suite threw: " + e.message);
    console.error(e);
  })
  .then(() => menubarTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the menu bar suite threw: " + e.message);
    console.error(e);
  })
  .then(() => touchTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the touch suite threw: " + e.message);
    console.error(e);
  })
  .then(() => pageInteractTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the Interact suite threw: " + e.message);
    console.error(e);
  })
  .then(() => phoneTests(test, eq, ok))
  .then(() => phoneReachTests(test, eq, ok))
  .then(() => phoneHandsTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the phone deck suite threw: " + e.message);
    console.error(e);
  })
  .then(() => channelRowsTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the channel rows suite threw: " + e.message);
    console.error(e);
  })
  .then(() => installTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the install suite threw: " + e.message);
    console.error(e);
  })
  .then(() => showTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the shows suite threw: " + e.message);
    console.error(e);
  })
  .then(() => wallTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the wall suite threw: " + e.message);
    console.error(e);
  })
  .then(() => wallChannelTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the wall channels suite threw: " + e.message);
    console.error(e);
  })
  .then(() => flowmapTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the flow map suite threw: " + e.message);
    console.error(e);
  })
  .then(() => cameraTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the camera suite threw: " + e.message);
    console.error(e);
  })
  .then(() => browserDeviceTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the browser devices suite threw: " + e.message);
    console.error(e);
  })
  .then(() => lanDeviceTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the other devices suite threw: " + e.message);
    console.error(e);
  })
  .then(() => agentsTests(test, eq, ok))
  .then(() => signInTests(test, eq, ok))
  .then(() => usersTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the connect an AI agent suite threw: " + e.message);
    console.error(e);
  })
  .then(() => recordingStopTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the stop recording suite threw: " + e.message);
    console.error(e);
  })
  .then(() => runningTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the what is running suite threw: " + e.message);
    console.error(e);
  })
  .then(() => sourceBackupTests(test, eq, ok))
  .then(() => sourceBackupFormTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the source backup suite threw: " + e.message);
    console.error(e);
  })
  .then(outputNumbersSuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the output numbers suite threw: " + e.message);
    console.error(e);
  })
  .then(() => dockPanelTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the panel maximise and pop out suite threw: " + e.message);
    console.error(e);
  })
  .then(numberKeySuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the number key suite threw: " + e.message);
    console.error(e);
  })
  .then(addSourcePickerSuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the add source picker suite threw: " + e.message);
    console.error(e);
  })
  .then(scopedSourcesSuite)
  .then(() => sourceChooserTests(test, eq, ok))
  .then(() => textSourceTests(test, eq, ok))
  .then(() => liveDataTests(test, eq, ok))
  .then(() => graphicTests(test, eq, ok))
  .then(() => galleryTests(test, eq, ok))
  .then(() => pluginGalleryTests(test, eq, ok))
  .then(() => storeTests(test, eq, ok))
  .then(() => mediaTests(test, eq, ok))
  .then(() => sourceFileTests(test, eq, ok))
  .then(() => errorActionTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the scoped sources suite threw: " + e.message);
    console.error(e);
  })
  .then(kitSuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the kit suite threw: " + e.message);
    console.error(e);
  })
  .then(() => mixerSettingsTests(test, eq, ok))
  .then(() => styleLinkTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the mixer settings suite threw: " + e.message);
    console.error(e);
  })
  .then(() => headendAdvancedTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the headend settings suite threw: " + e.message);
    console.error(e);
  })
  .then(() => outputsEditTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the output edit suite threw: " + e.message);
    console.error(e);
  })
  .then(() => headendStationTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the headend station suite threw: " + e.message);
    console.error(e);
  })
  .then(() => headendSetupTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the headend setup suite threw: " + e.message);
    console.error(e);
  })
  .then(() => headendPictureTests(test, eq, ok))
  .catch((e) => {
    failed += 1;
    line("fail", "the headend picture suite threw: " + e.message);
    console.error(e);
  })
  .then(designerFixtureSuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the designer fixture suite threw: " + e.message);
    console.error(e);
  })
  .then(sceneTabsSuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the scene tab suite threw: " + e.message);
    console.error(e);
  })
  .then(liveSuite)
  .catch((e) => {
    failed += 1;
    line("fail", "the live suite threw: " + e.message);
    console.error(e);
  })
  .then(summarise);
