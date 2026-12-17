// One panel bigger, or somewhere else: maximise inside the window, full
// screen, a window of its own, and the keyboard moves in a panel's menu.
//
// Fetched the first time any of them is asked for, so a page that never uses
// them never downloads this. Maximise and full screen never touch the split
// tree, which is why restoring puts every panel back exactly where it was. A
// panel popped out leaves the tree, and the place it came from is kept with it
// so closing its window puts it back there.

import * as model from './dock-model.js';
import { get } from './registry.js';
import { toast } from './toast.js';

const DESKTOP = /GodwinMix-Desktop/.test(navigator.userAgent);
const CHANNEL = 'gmx-dock';
const windows = new Map();
let channel = null;

const title = id => get(id)?.title || id;
function say(workspace, text) { workspace.live.textContent = text; }
/** Ask the desktop shell for something; it cancels the navigation itself. */
function shell(what) { location.href = 'godwinmix://' + what; }

export function toggleMax(workspace, id) {
  if (workspace.full) return leave(workspace);
  if (workspace.state.max === id) restore(workspace);
  else maximise(workspace, id);
}

export function maximise(workspace, id) {
  let group = model.leaves(workspace.state.tree).find(g => g.tabs.includes(id));
  if (!group) { workspace.show(id); group = model.leaves(workspace.state.tree).find(g => g.tabs.includes(id)); }
  if (!group) return;
  group.active = id;
  workspace.state.max = id;
  workspace.render();
  say(workspace, title(id) + ' maximised. Esc restores the layout.');
}

export function restore(workspace) {
  const id = workspace.state.max;
  workspace.state.max = null;
  workspace.render();
  if (id) workspace.frames.get(id)?.element.querySelector('.dock-handle')?.focus();
  say(workspace, 'Layout restored');
}

/** The panel over the whole screen: the window full screen and the panel over all of it. */
export function fullscreen(workspace, id) {
  if (workspace.full) return leave(workspace);
  const before = workspace.state.max;
  if (!workspace.solo) maximise(workspace, id);
  workspace.full = { id, before };
  workspace.root.classList.add('dock-full');
  if (DESKTOP) shell('fullscreen?on=1');
  else {
    document.documentElement.requestFullscreen?.({ navigationUI: 'hide' }).catch(() => {});
    // The browser's own Esc leaves its full screen without a key event.
    const changed = () => {
      if (document.fullscreenElement) return;
      document.removeEventListener('fullscreenchange', changed);
      if (workspace.full) leave(workspace);
    };
    document.addEventListener('fullscreenchange', changed);
  }
  say(workspace, title(id) + ' full screen. Esc leaves.');
}

/** Esc: out of full screen first, then out of maximised. */
export function leave(workspace) {
  const full = workspace.full;
  if (!full) return restore(workspace);
  workspace.full = null;
  workspace.root.classList.remove('dock-full');
  if (DESKTOP) shell('fullscreen?on=0');
  else if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  if (workspace.solo) return;
  if (full.before) maximise(workspace, full.before);
  else restore(workspace);
}

/** Where a panel sits, enough to put it back: its group, or the side of the split it had. */
export function placeOf(tree, id, parent = null) {
  if (!tree) return null;
  if (tree.tabs) {
    if (!tree.tabs.includes(id)) return null;
    const mates = tree.tabs.filter(t => t !== id);
    if (mates.length) return { id, with: mates, edge: 'center', index: tree.tabs.indexOf(id) };
    if (!parent) return { id, with: [], edge: 'center' };
    const first = parent.a === tree, other = first ? parent.b : parent.a;
    return { id, with: model.leaves(other).flatMap(n => n.tabs), edge: parent.axis === 'x' ? (first ? 'left' : 'right') : (first ? 'top' : 'bottom'), ratio: parent.ratio };
  }
  return placeOf(tree.a, id, tree) || placeOf(tree.b, id, tree);
}

/** Put a panel back where `place` says, or as near as the layout now allows. */
export function putBack(tree, place) {
  const { id } = place;
  tree = model.remove(tree, id);
  if (!tree) return model.leaf([id]);
  const present = new Set(model.leaves(tree).flatMap(n => n.tabs));
  const near = (place.with || []).filter(t => present.has(t));
  if (!near.length) {
    const group = model.leaves(tree)[0];
    group.tabs.push(id); group.active = id;
    return tree;
  }
  if (place.edge === 'center') {
    const group = model.leaves(tree).find(g => g.tabs.includes(near[0]));
    group.tabs.splice(Math.min(place.index ?? group.tabs.length, group.tabs.length), 0, id);
    group.active = id;
    return tree;
  }
  // The smallest part of the tree that holds what used to be beside it.
  const want = new Set(near);
  function holds(node) { return model.leaves(node).flatMap(n => n.tabs).filter(t => want.has(t)).length === want.size; }
  function into(node) {
    if (!node.tabs && holds(node.a)) return { ...node, a: into(node.a) };
    if (!node.tabs && holds(node.b)) return { ...node, b: into(node.b) };
    const before = place.edge === 'left' || place.edge === 'top', mine = model.leaf([id]);
    return { axis: place.edge === 'left' || place.edge === 'right' ? 'x' : 'y', ratio: place.ratio || .5, a: before ? mine : node, b: before ? node : mine };
  }
  return into(tree);
}

export function popOut(workspace, id) {
  if (workspace.solo || workspace.phone) return;
  if (workspace.full) leave(workspace);
  const place = placeOf(workspace.state.tree, id) || { id, with: [], edge: 'center' };
  workspace.state.popped = [...workspace.state.popped.filter(p => p.id !== id), place];
  if (workspace.state.max === id) workspace.state.max = null;
  workspace.state.tree = model.remove(workspace.state.tree, id);
  workspace.render();
  watch(workspace);
  if (!open(id)) {
    dockBack(workspace, id);
    toast({ text: 'The browser blocked the new window. Allow pop ups for this page and try again.', kind: 'warning' });
    return;
  }
  say(workspace, title(id) + ' is in its own window. Close that window to put it back.');
}

function open(id) {
  if (DESKTOP) { shell('panel-window?id=' + encodeURIComponent(id) + '&title=' + encodeURIComponent(title(id))); return true; }
  const url = new URL(location.href);
  url.search = '?panel=' + encodeURIComponent(id);
  url.hash = '';
  const win = window.open(url.href, 'gmx-panel-' + id, 'popup,width=900,height=640');
  if (win) windows.set(id, win);
  return !!win;
}

export function dockBack(workspace, id) {
  if (workspace.solo) {
    if (DESKTOP) shell('panel-close');
    else { channel?.postMessage({ closed: id }); window.close(); }
    return;
  }
  const place = workspace.state.popped.find(p => p.id === id);
  if (!place) return;
  workspace.state.popped = workspace.state.popped.filter(p => p.id !== id);
  workspace.state.tree = putBack(workspace.state.tree, place);
  windows.get(id)?.close();
  windows.delete(id);
  workspace.render();
  say(workspace, title(id) + ' is back in the main window');
}

/**
 * The main window hears when a panel's window closes: from the desktop shell,
 * which sees the window go, and from the window itself over a
 * BroadcastChannel in a browser. On a fresh start the panels that were out are
 * opened again; a browser that will not open them unasked gets them back here.
 */
export function watch(workspace) {
  if (workspace.watching) return;
  workspace.watching = true;
  addEventListener('gmx-panel-closed', e => dockBack(workspace, e.detail));
  const seen = new Set();
  if (typeof BroadcastChannel === 'function') {
    channel = new BroadcastChannel(CHANNEL);
    channel.onmessage = ({ data }) => {
      if (data?.closed) dockBack(workspace, data.closed);
      if (data?.open) { seen.add(data.open); claim(workspace, data.open); }
    };
    channel.postMessage({ ping: true });
  }
  const restart = [...workspace.state.popped];
  if (!restart.length) return;
  // The desktop shell answers one navigation at a time, so they are spaced.
  setTimeout(() => restart.forEach(({ id }, n) => setTimeout(() => {
    if (seen.has(id) || !workspace.state.popped.some(p => p.id === id)) return;
    if (DESKTOP) open(id);
    else dockBack(workspace, id);
  }, n * 300)), 600);
}

/** A panel window that says it is open, after this page or that one reloaded, is out of the tree here. */
function claim(workspace, id) {
  if (workspace.state.popped.some(p => p.id === id)) return;
  const place = placeOf(workspace.state.tree, id);
  if (!place) return;
  workspace.state.popped.push(place);
  workspace.state.tree = model.remove(workspace.state.tree, id);
  workspace.render();
}

/** This page is one panel's own window. */
export function solo(workspace) {
  document.title = 'GodwinMix: ' + title(workspace.solo);
  if (typeof BroadcastChannel !== 'function') return;
  channel = new BroadcastChannel(CHANNEL);
  const id = workspace.solo;
  const here = () => channel.postMessage({ open: id });
  channel.onmessage = ({ data }) => { if (data?.ping) here(); };
  here();
  addEventListener('pagehide', e => { if (!e.persisted && !DESKTOP) channel.postMessage({ closed: id }); });
}

/** Menu: Move left, right, up or down. Into the next group that way, or out to that side at the edge. */
export function nudge(workspace, id, dir) {
  const box = { x: 0, y: 0, w: workspace.root.clientWidth || 1000, h: workspace.root.clientHeight || 600 };
  const rects = model.rectangles(workspace.state.tree, box).panels;
  const mine = rects.find(r => r.node.tabs.includes(id));
  if (!mine) return;
  const cx = r => r.x + r.w / 2, cy = r => r.y + r.h / 2;
  const across = dir === 'left' || dir === 'right', sign = dir === 'left' || dir === 'up' ? -1 : 1;
  const overlap = r => across ? r.y < mine.y + mine.h && r.y + r.h > mine.y : r.x < mine.x + mine.w && r.x + r.w > mine.x;
  const gap = r => across ? (cx(r) - cx(mine)) * sign : (cy(r) - cy(mine)) * sign;
  const next = rects.filter(r => r !== mine && overlap(r) && gap(r) > 0).sort((a, b) => gap(a) - gap(b))[0];
  const side = { left: 'left', right: 'right', up: 'top', down: 'bottom' }[dir];
  if (next) workspace.move(id, next.node.active, 'center');
  else if (mine.node.tabs.length > 1) workspace.move(id, mine.node.tabs.find(t => t !== id), side);
  else workspace.move(id, null, side);
}

/** Menu: Split out of group, to the right of the group it was in. */
export function splitOut(workspace, id) {
  const group = model.leaves(workspace.state.tree).find(g => g.tabs.includes(id));
  const mate = group?.tabs.find(t => t !== id);
  if (mate) workspace.move(id, mate, 'right');
}
