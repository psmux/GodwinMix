// The Programme monitor's picture: its cell on the mosaic, or the programme
// feed once the monitor is wider than that cell.
//
// A cell is a fraction of the sheet, and on a large or high density screen
// that fraction is softer than the monitor it is drawn in. The programme feed
// (`ext.programme`, `preview/feed.rs` in the core) is the programme itself,
// scaled once from the canvas to the width asked, so it is asked for at the
// monitor's own device pixels, at most 1080p and at the monitor's rate. It is
// one JPEG encode on the core, made only while this monitor shows it, and the
// mosaic goes on serving the tray and the preview pane as before.
//
// Its own module, so panel.js stays about the panel.

import { MAX_PICTURE_WIDTH } from "../../client/frames.js";
import { attachCell, monitorFps } from "./monitor-rate.js";

/**
 * The width to ask the programme feed for, or 0 when the mosaic's cell is
 * already as wide as the monitor and the feed would add nothing.
 */
export function programmeFeedWidth(deviceWidth, sheetWidth, cols) {
  if (!cols || !sheetWidth || !deviceWidth) return 0;
  const cell = Math.floor(sheetWidth / cols);
  if (deviceWidth <= cell) return 0;
  return Math.min(MAX_PICTURE_WIDTH, deviceWidth) & ~1;
}

/** Paint the monitor from the feed at `width`, or from `cell` when it is 0. */
export function showProgramme(panel, cell, width) {
  const rate = monitorFps("programme");
  const client = panel.client;
  if (width && client.programme) {
    const ask = { width, fps: rate };
    if (!panel.feedWant) panel.feedWant = client.want("programme", ask);
    else if (width !== panel.feedWidth || rate !== panel.attachedRate) panel.feedWant.update(ask);
    panel.feedWidth = width;
    if (panel.attachedCell !== "feed") {
      if (panel.detach) panel.detach();
      panel.detach = client.programme.attach(panel.canvas);
      panel.attachedCell = "feed";
    }
    panel.attachedRate = rate;
    return;
  }
  releaseFeed(panel);
  if (cell !== panel.attachedCell || rate !== panel.attachedRate || (!panel.detach && cell !== null)) {
    if (panel.detach) panel.detach();
    panel.detach = cell === null ? null : attachCell(client.sheet, panel.canvas, cell, "programme");
    panel.attachedCell = cell;
    panel.attachedRate = rate;
  }
}

/** Give the feed back, so the core takes its branch off the programme. */
export function releaseFeed(panel) {
  if (!panel.feedWant) return;
  panel.feedWant.release();
  panel.feedWant = null;
  panel.feedWidth = 0;
  if (panel.attachedCell === "feed") {
    if (panel.detach) panel.detach();
    panel.detach = null;
    panel.attachedCell = undefined;
  }
}
