import { el } from './dom.js';
import * as model from './dock-model.js';
import * as registry from './registry.js';
import { gestures } from './dock-pointer.js';
import { positionWorkspace } from './dock-geometry.js';
import { phoneOwns, watchWidth } from './phone-mode.js';
// Layout dialogs load only when an operator opens them.
import { lazyAction } from './lazy-action.js';
const workspaceMenu = lazyAction(() => import('./dock-menu.js').then(m => m.workspaceMenu), 'Open workspace controls');
const panelMenu = lazyAction(() => import('./dock-menu.js').then(m => m.panelMenu), 'Open panel controls');
// Maximise, full screen, pop out and the keyboard moves, fetched on first use.
export const view = (name, ...args) => import('./dock-view.js').then(m => m[name](...args));

export class Workspace {
  constructor(host, client, layout) {
    this.client = client;
    this.layout = layout;
    // `?panel=<id>`: this page is one panel's own window, and saves nothing.
    this.solo = new URLSearchParams(location.search).get('panel');
    this.state = this.solo ? { tree: model.leaf([this.solo]), hidden: [], popped: [] } : model.load(layout);
    this.frames = new Map();
    this.splits = new Map();
    this.root = el('section.dock-workspace', { 'aria-label': 'Broadcast workspace' });
    this.toolbar = el('nav.dock-toolbar', { 'aria-label': 'Workspace controls' }, [
      el('span', { text: 'WORKSPACE' }),
      el('button.btn.sm', { text: 'Panels and layout', onclick: () => workspaceMenu(this) }),
      el('span.dock-hint', { text: 'Drag a title or tab to move a panel. Double click it to maximise. Its menu has the rest.' }),
    ]);
    if (this.solo) { host.classList.add('dock-solo'); view('solo', this); }
    else if (this.state.popped.length) view('watch', this);
    this.keys = e => {
      if (e.key === 'Escape' && (this.state.max || this.full) && !e.defaultPrevented && !e.target.closest?.('input,textarea,select,dialog,[role=dialog],[contenteditable]')) view('leave', this);
    };
    addEventListener('keydown', this.keys);
    host.append(this.toolbar, this.root);
    this.observer = new ResizeObserver(() => this.schedule());
    this.observer.observe(this.root);
    this.live = el('span.sr-only', { 'aria-live': 'polite' });
    this.root.append(this.live);
    watchWidth(this);
  }
  sync() {
    if (!this.solo) model.adopt(this.state, registry.list());
    this.render();
  }
  schedule() {
    if (!this.raf) this.raf = requestAnimationFrame(() => { this.raf = 0; this.position(); });
  }
  render() {
    if (phoneOwns(this)) return;
    const groups = model.leaves(this.state.tree);
    const active = new Set(groups.map(n => n.active));
    const present = new Set(groups.flatMap(n => n.tabs));
    for (const [id, frame] of this.frames) {
      if (active.has(id)) continue;
      if (present.has(id) && typeof frame.made.node.setWorkspaceActive === 'function') {
        try {
          if (!frame.element.hidden) frame.made.node.setWorkspaceActive(false);
          frame.element.hidden = true;
          continue;
        } catch (error) { console.error('Panel suspension failed', id, error); }
      }
      frame.made.destroy();
      frame.element.remove();
      this.frames.delete(id);
    }
    for (const group of groups) {
      const id = group.active;
      const stale = this.frames.get(id);
      if (stale?.made.unavailable && registry.get(id)) { stale.made.destroy(); stale.element.remove(); this.frames.delete(id); }
      if (!this.frames.has(id)) this.create(id);
      const frame = this.frames.get(id);
      if (!frame) continue;
      if (frame.element.hidden) {
        frame.element.hidden = false;
        try { frame.made.node.setWorkspaceActive(true); } catch (error) { console.error('Panel activation failed', id, error); }
      }
      frame.max.ariaPressed = String(this.state.max === id);
      frame.tabs.replaceChildren(...group.tabs.map(tab => gestures(this, el('button.dock-tab', {
        text: registry.get(tab)?.title || tab, role: 'tab', 'aria-selected': String(tab === id), tabindex: tab === id ? 0 : -1,
        title: 'Drag to move, double click to maximise', onclick: () => this.activate(group, tab), ondblclick: () => view('toggleMax', this, tab),
        onkeydown: e => {
          const delta = e.key === 'ArrowLeft' ? -1 : e.key === 'ArrowRight' ? 1 : 0;
          if (!delta) return;
          e.preventDefault();
          this.activate(group, group.tabs[(group.tabs.indexOf(tab) + delta + group.tabs.length) % group.tabs.length]);
        },
      }), tab)));
    }
    if (this.state.max && !active.has(this.state.max)) this.state.max = null;
    this.position();
    if (!this.solo) model.save(this.state);
  }
  activate(group, id) {
    if (this.phone) return this.phone.open(id);
    group.active = id;
    this.render();
    this.frames.get(id)?.tabs.querySelector('[aria-selected="true"]')?.focus();
  }
  create(id) {
    const made = registry.instantiate(id, this.client, {}) || {
      node: el('p.dim.pad', { text: 'This panel is unavailable. Reload plugin panels or close it here.' }),
      unavailable: true, destroy() { this.node.remove(); },
    };
    const title = registry.get(id)?.title || id;
    const handle = el('button.dock-handle', { text: title, title: 'Drag to move, double click to maximise', 'aria-label': 'Move ' + title, ondblclick: () => view('toggleMax', this, id) });
    const max = el('button', { text: '⤢', title: 'Maximise or restore (Esc)', 'aria-label': 'Maximise ' + title, onclick: () => view('toggleMax', this, id) });
    const tabs = el('div.dock-tabs', { role: 'tablist', 'aria-label': title + ' group' });
    const bar = el('div.dock-title', {}, [handle, max,
      el('button', { text: '⛶', title: 'Full screen', 'aria-label': title + ' full screen', onclick: () => view('fullscreen', this, id) }),
      el('button', { text: '⋯', title: 'Panel actions', 'aria-label': title + ' panel actions', onclick: () => panelMenu(this, id) }),
      el('button', { text: '×', title: this.solo ? 'Back to the main window' : 'Close panel', 'aria-label': 'Close ' + title, onclick: () => this.solo ? view('dockBack', this, id) : this.hide(id) }),
    ]);
    const element = el('section.dock-frame', { 'data-dock-panel': id, 'aria-label': title }, [bar, tabs, el('div.dock-content', {}, [made.node])]);
    this.frames.set(id, { element, tabs, made, max });
    this.root.append(element);
    gestures(this, handle, id);
  }
  position() {
    if (!this.phoneMode) positionWorkspace(this);
  }

  move(id, target, edge) {
    if (this.state.max) this.state.max = null;
    this.state.tree = model.dock(this.state.tree, id, target, edge);
    this.live.textContent = `${registry.get(id)?.title || id} moved ${edge === 'center' ? 'into group' : 'to ' + edge}`;
    this.render();
  }
  hide(id) {
    this.state.tree = model.remove(this.state.tree, id);
    if (!this.state.hidden.includes(id)) this.state.hidden.push(id);
    this.render();
    this.toolbar.querySelector('button').focus();
  }
  show(id) {
    if (this.phone) return this.phone.open(id);
    this.state.hidden = this.state.hidden.filter(x => x !== id);
    // Already open somewhere: bring that tab forward. Adding it again put a
    // second "Channels" tab beside the first.
    const open = model.leaves(this.state.tree).find(g => g.tabs.includes(id));
    if (open) { open.active = id; this.render(); return; }
    const group = model.leaves(this.state.tree)[0];
    if (group) { group.tabs.push(id); group.active = id; }
    else this.state.tree = model.leaf([id]);
    this.render();
  }
  reset() {
    this.state = { tree: model.initial(this.layout), hidden: [], popped: this.state.popped, max: null };
    this.sync();
  }
  destroy() {
    this.phone?.destroy();
    this.observer.disconnect();
    removeEventListener('keydown', this.keys);
    cancelAnimationFrame(this.raf);
    for (const frame of this.frames.values()) frame.made.destroy();
    this.frames.clear();
  }
}
