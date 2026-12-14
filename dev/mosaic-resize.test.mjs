// Run with node --test dev/mosaic-resize.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { SheetPainter } from "../ui/client/frames.js";

globalThis.HTMLElement = class {};
globalThis.customElements = { define() {} };
globalThis.window = { godwinmixPanels: [], devicePixelRatio: 1 };
globalThis.document = { hidden: false };
const { default: ProgramPanel } = await import("../ui/panels/multiview/panel.js");

test("a missing grid during a rebuild does not request another resize", () => {
  const widths = [];
  const update = ({ width }) => widths.push(width);
  const panel = new ProgramPanel();
  panel.visible = true;
  panel.note = {};
  panel.canvas = { getBoundingClientRect: () => ({ width: 320 }) };
  panel.client = {
    state: {},
    sheet: { attach: () => () => {} },
    want(_, request) { update(request); return { update }; },
  };
  for (const cols of [0, 2, 0, 2, 0, 3, 1]) {
    panel.client.state.multiview = { enabled: true, cols, cells: cols ? [{ index: 0, source: null }] : [] };
    panel.retune();
  }
  assert.deepEqual(widths, [320, 640, 960, 320]);
});

test("a resized grid never crops the old sheet, even if decode completes late", async (t) => {
  const painter = new SheetPainter();
  t.after(() => painter.destroy());
  const layout = width => ({
    width, height: width * 9 / 16,
    cells: [{ index: 1, x: width / 2, y: 0, w: width / 2, h: width * 9 / 32 }],
  });
  const draws = [];
  const ctx = { drawImage: (image, x) => draws.push([image.width, x]) };
  const tile = { width: 160, height: 90, getContext: () => ctx };
  painter.setLayout(layout(640));
  painter.bitmap = { width: 640, height: 360 };
  painter.attach(tile, 1);
  globalThis.createImageBitmap = async () => ({ width: 640, height: 360 });
  const pending = painter.push({ jpeg: new Uint8Array() });
  painter.setLayout(layout(960));
  painter.attach(tile, 1);
  await pending;
  painter.attach(tile, 1);
  assert.deepEqual(draws, [[640, 320]]);
  globalThis.createImageBitmap = async () => ({ width: 960, height: 540 });
  await painter.push({ jpeg: new Uint8Array() });
  painter.attach(tile, 1);
  assert.deepEqual(draws, [[640, 320], [960, 480]]);
});
