import { el } from './dom.js';
import { place } from './dock-geometry.js';
import { save, leaves } from './dock-model.js';

function track(event, move, finish) {
  const abort = new AbortController();
  const options = { signal: abort.signal };
  const end = e => {
    if (e.pointerId !== undefined && e.pointerId !== event.pointerId) return;
    abort.abort(); finish(e.type === 'pointerup', e);
  };
  window.addEventListener('pointermove', e => { if (e.pointerId === event.pointerId) move(e); }, options);
  window.addEventListener('pointerup', end, options);
  window.addEventListener('pointercancel', end, options);
  window.addEventListener('blur', end, options);
  window.addEventListener('keydown', e => { if (e.key === 'Escape') end(e); }, options);
  event.preventDefault();
}
/** Drag `handle`, a panel's title or one of its tabs, to move panel `id`. Returns the handle. */
export function gestures(workspace, handle, id) {
  handle.addEventListener('pointerdown', start => {
    if (start.button !== 0 || workspace.solo || workspace.root.clientWidth <= 760) return;
    const overlay = el('div.dock-target', { 'aria-hidden': 'true' });
    // The rest of its own group: dropping it on an edge of that splits it out.
    const mates = leaves(workspace.state.tree).find(g => g.tabs.includes(id))?.tabs.filter(t => t !== id) || [];
    let target, edge, dragging = false, pending = 0;
    function update(e) {
      if (Math.hypot(e.clientX - start.clientX, e.clientY - start.clientY) < 6 && !dragging) return;
      dragging = true;
      document.body.classList.add('dock-dragging');
      if (!overlay.isConnected) workspace.root.append(overlay);
      target = undefined;
      const root = workspace.root.getBoundingClientRect(), x = e.clientX - root.left, y = e.clientY - root.top;
      // Close to the workspace's own border: that whole side of it.
      const side = x < 0 || y < 0 || x > root.width || y > root.height ? null
        : x < 16 ? 'left' : x > root.width - 16 ? 'right' : y < 16 ? 'top' : y > root.height - 16 ? 'bottom' : null;
      if (side) {
        target = null; edge = side;
        const across = side === 'left' || side === 'right', w = across ? root.width * .3 : root.width, h = across ? root.height : root.height * .3;
        place(overlay, { x: side === 'right' ? root.width - w : 0, y: side === 'bottom' ? root.height - h : 0, w, h });
        overlay.textContent = 'Dock along the ' + side;
      } else for (const [other, frame] of workspace.frames) {
        const own = other === id || mates.includes(other);
        if (frame.element.hidden || (own && !mates.length)) continue;
        const r = frame.element.getBoundingClientRect();
        if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) continue;
        const fx = (e.clientX - r.left) / r.width, fy = (e.clientY - r.top) / r.height;
        edge = fx < .24 ? 'left' : fx > .76 ? 'right' : fy < .24 ? 'top' : fy > .76 ? 'bottom' : 'center';
        if (own && edge === 'center') break;
        target = other === id ? mates[0] : other;
        const box = { x: r.left - root.left, y: r.top - root.top, w: r.width, h: r.height };
        if (edge === 'left' || edge === 'right') { box.w /= 2; if (edge === 'right') box.x += box.w; }
        if (edge === 'top' || edge === 'bottom') { box.h /= 2; if (edge === 'bottom') box.y += box.h; }
        place(overlay, box);
        overlay.textContent = edge === 'center' ? 'Group as tabs' : 'Split ' + edge;
      }
      overlay.hidden = target === undefined;
    }
    track(start, e => {
      cancelAnimationFrame(pending);
      pending = requestAnimationFrame(() => update(e));
    }, (commit, e) => {
      cancelAnimationFrame(pending);
      if (commit) update(e);
      overlay.remove();
      document.body.classList.remove('dock-dragging');
      if (commit && target !== undefined) workspace.move(id, target, edge);
    });
  });
  return handle;
}
export function splitter(workspace, rect) {
  const horizontal = rect.node.axis === 'x';
  const node = el('div.dock-splitter', { role: 'separator', tabindex: 0,
    'aria-label': 'Resize workspace panes', 'aria-orientation': horizontal ? 'vertical' : 'horizontal',
    'aria-valuemin': 15, 'aria-valuemax': 85, 'aria-valuenow': Math.round(rect.node.ratio * 100),
    'data-axis': rect.node.axis,
  });
  place(node, rect);
  workspace.root.append(node);
  const change = value => { rect.node.ratio = Math.max(.15, Math.min(.85, value)); workspace.schedule(); };
  node.addEventListener('keydown', e => {
    const delta = ['ArrowLeft', 'ArrowUp'].includes(e.key) ? -.025 : ['ArrowRight', 'ArrowDown'].includes(e.key) ? .025 : 0;
    if (!delta) return;
    e.preventDefault();
    change(rect.node.ratio + delta);
    save(workspace.state);
  });
  node.addEventListener('pointerdown', e => {
    if (e.button !== 0) return;
    const root = workspace.root.getBoundingClientRect(), original = rect.node.ratio;
    document.body.classList.add('dock-dragging');
    track(e, move => {
      const point = horizontal ? move.clientX - root.left - rect.box.x : move.clientY - root.top - rect.box.y;
      change(point / ((horizontal ? rect.box.w : rect.box.h) - 6));
    }, commit => {
      if (!commit) change(original);
      document.body.classList.remove('dock-dragging');
      save(workspace.state);
    });
  });
  return node;
}
