// The picture in Studio mode's preview pane. Its own module so studio.js
// stays about the controls. Three ways to fill it, by what is in preview
// (studio-next.js):
//
// * a scene armed on the core: the core's preview stream. `ext.preview` is
//   what builds that compositor, asked for only in Studio mode, with a scene
//   armed, and while somebody can see it;
// * a single source: its own tile out of the mosaic the programme monitor
//   already receives, which costs nothing more;
// * what is on air, with nothing armed: the programme return out of that
//   same mosaic, because that is the picture Take would put up;
// * a suggested scene, which nobody armed: drawn on this page out of that
//   same mosaic, cell by cell at the scene's boxes, as the Scenes panel draws
//   its pictures. Nothing more is asked of the core for it.

import { pictureWidthFor } from "../../client/frames.js";
import { settings } from "../../shell/settings.js";
import { drawScene } from "../scenes/draw.js";
import { sceneKit } from "./studio-next.js";
import { resolve } from "./studio-armed.js";
import { attachCell, monitorFps, pacedObserver } from "./monitor-rate.js";

/** The mosaic cell a source is drawn in, or null. */
function cellOf(s, source) {
  const cells = (s.layout && s.layout.cells) || (s.multiview && s.multiview.cells) || [];
  const cell = cells.find((c) => c.source === source);
  return cell ? cell.index : null;
}

export function retunePreview(panel, s) {
  const seen = settings().producer && panel.visible && panel.workspaceActive !== false && !document.hidden;
  const next = seen ? resolve(panel, s) : null;
  if (!next) return releasePreview(panel);
  // With nothing armed, Preview holds what is on air, and Take would put up
  // the same picture again: the programme return, with the scene's filters
  // and keys. Drawn from the raw cells it showed Scene 2 in colour beside a
  // black and white Programme.
  if (next.why === "live") return panel.feedWant ? showFeed(panel) : showTile(panel, panel.programCell(s));
  if (next.kind === "source") return showTile(panel, cellOf(s, next.id));
  if (next.why !== "armed") return showDrawn(panel);
  showStream(panel);
}

function showTile(panel, cell) {
  releaseStream(panel);
  stopDrawing(panel);
  if (cell === null) return detach(panel);
  const rate = monitorFps("preview");
  if (panel.previewCell !== cell || panel.previewRate !== rate) {
    detach(panel);
    panel.detachPreview = attachCell(panel.client.sheet, panel.previewCanvas, cell, "preview");
    panel.previewCell = cell;
    panel.previewRate = rate;
  }
  size(panel);
}

/**
 * What is on air, from the programme feed the Programme monitor already
 * holds once it is wider than its cell: the same sharp picture, at no cost.
 */
function showFeed(panel) {
  releaseStream(panel);
  stopDrawing(panel);
  if (!panel.previewFeed) {
    detach(panel);
    panel.detachPreview = panel.client.programme.attach(panel.previewCanvas);
    panel.previewFeed = true;
  }
  size(panel);
}

/** A suggestion, put together from the mosaic each time a sheet arrives. */
function showDrawn(panel) {
  releaseStream(panel);
  detach(panel);
  size(panel);
  const rate = monitorFps("preview");
  if (panel.offDrawn && panel.drawnRate === rate) return;
  stopDrawing(panel);
  panel.drawnRate = rate;
  panel.offDrawn = panel.client.sheet.observe(pacedObserver("preview", (bitmap, layout) => {
    const kit = sceneKit(panel);
    const next = panel.next;
    const view = kit && next && next.kind === "scene" ? kit.view(next.id) : null;
    if (!view) return;
    const cells = new Map((layout.cells || []).filter((c) => c.source).map((c) => [c.source, c]));
    drawScene(panel.previewCanvas, view, kit.mirror, cells, bitmap);
  }));
}

function showStream(panel) {
  stopDrawing(panel);
  if (panel.previewCell !== undefined || panel.previewFeed) detach(panel);
  const box = panel.previewCanvas.getBoundingClientRect();
  // The core makes this stream for this page alone, so the cap is asked of it.
  const fps = monitorFps("preview");
  // One picture, at the pane's device pixels up to 1080p. The core makes
  // its tiles to match (`multiview::tile_width_for`), so the armed scene is
  // as sharp as the pane.
  const width = panel.resizeTimer && panel.previewWant ? panel.lastPreviewWidth : pictureWidthFor(box.width || 320);
  if (!panel.previewWant) panel.previewWant = panel.client.want("preview", { fps, width });
  else if (width !== panel.lastPreviewWidth || fps !== panel.lastPreviewFps) {
    panel.previewWant.update({ fps, width });
  }
  panel.lastPreviewWidth = width;
  panel.lastPreviewFps = fps;
  size(panel);
  if (!panel.detachPreview) panel.detachPreview = panel.client.preview.attach(panel.previewCanvas);
}

/** The backing store follows the element at the device's pixel ratio. */
function size(panel) {
  const box = panel.previewCanvas.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = Math.round((box.width || 320) * dpr);
  const h = Math.round((w * 9) / 16);
  if (!panel.resizeTimer && w > 0 && (panel.previewCanvas.width !== w || panel.previewCanvas.height !== h)) {
    panel.previewCanvas.width = w;
    panel.previewCanvas.height = h;
  }
}

function releaseStream(panel) {
  if (panel.previewWant) {
    panel.previewWant.release();
    panel.previewWant = null;
  }
}

function stopDrawing(panel) {
  if (panel.offDrawn) panel.offDrawn();
  panel.offDrawn = null;
}

function detach(panel) {
  if (panel.detachPreview) panel.detachPreview();
  panel.detachPreview = null;
  panel.previewCell = undefined;
  panel.previewFeed = false;
}

export function releasePreview(panel) {
  releaseStream(panel);
  stopDrawing(panel);
  detach(panel);
}
