import * as model from './dock-model.js';
import { splitter } from './dock-pointer.js';

export function positionWorkspace(workspace) {
  const box = { x: 0, y: 0, w: workspace.root.clientWidth, h: workspace.root.clientHeight };
  const result = model.rectangles(workspace.state.tree, box);
  for (const rect of result.panels) {
    const frame = workspace.frames.get(rect.node.active);
    if (frame) place(frame.element, rect);
  }
  // A maximised panel takes the whole workspace; the tree under it is untouched.
  const max = workspace.frames.get(workspace.state.max);
  workspace.root.classList.toggle('dock-maxed', !!max);
  for (const frame of workspace.frames.values()) frame.element.classList.toggle('dock-max', frame === max);
  if (max) place(max.element, box);
  const current = new Set(result.splits.map(r => r.node));
  for (const [tree, entry] of workspace.splits) {
    if (!current.has(tree)) { entry.element.remove(); workspace.splits.delete(tree); }
  }
  for (const rect of result.splits) {
    let entry = workspace.splits.get(rect.node);
    if (!entry) { entry = { element: splitter(workspace, rect), rect }; workspace.splits.set(rect.node, entry); }
    Object.assign(entry.rect, rect);
    place(entry.element, rect);
    entry.element.setAttribute('aria-valuenow', Math.round(rect.node.ratio * 100));
  }
}
export function place(element, r) {
  Object.assign(element.style, { left: r.x + 'px', top: r.y + 'px', width: Math.max(0, r.w) + 'px', height: Math.max(0, r.h) + 'px' });
}
