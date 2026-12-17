import { el } from './dom.js';
import { modal } from './modal.js';
import { list, get } from './registry.js';
import { leaves } from './dock-model.js';
import { savedLayouts, readyLayouts } from './dock-presets.js';
import * as view from './dock-view.js';

export function workspaceMenu(workspace) {
  const hidden = new Set(workspace.state.hidden);
  const body = el('div.col.dock-manager', {}, list().filter(s => !s.slots.includes('header') && !s.slots.includes('modal')).map(spec =>
    el('button.btn', { text: (hidden.has(spec.id) ? 'Show ' : 'Close ') + spec.title,
      onclick: () => { if (hidden.has(spec.id)) workspace.show(spec.id); else workspace.hide(spec.id); dialog.close(); },
    })));
  body.append(el('button.btn', { text: 'Reset workspace', onclick: () => { workspace.reset(); dialog.close(); } }));
  body.append(readyLayouts(workspace, () => dialog.close()));
  body.append(savedLayouts(workspace, () => dialog.close()));
  const dialog = modal({ title: 'Panels and layout', body });
}
export function panelMenu(workspace, id) {
  const name = get(id)?.title || id;
  const act = (text, run) => el('button.btn', { text, onclick: () => { dialog.close(); run(); } });
  const views = el('div.dock-manager.col', {}, workspace.solo ? [
    act('Full screen', () => view.fullscreen(workspace, id)),
    act('Back to the main window', () => view.dockBack(workspace, id)),
  ] : [
    act(workspace.state.max === id ? 'Restore layout' : 'Maximise in this window', () => view.toggleMax(workspace, id)),
    act('Full screen', () => view.fullscreen(workspace, id)),
    act('Pop out into its own window', () => view.popOut(workspace, id)),
  ]);
  const dialog = modal({ title: name, body: views });
  if (workspace.solo) return;
  const group = leaves(workspace.state.tree).find(g => g.tabs.includes(id));
  const moves = el('div.row', {}, [['left', 'Move left'], ['right', 'Move right'], ['up', 'Move up'], ['down', 'Move down']].map(([dir, text]) =>
    act(text, () => view.nudge(workspace, id, dir))));
  if (group?.tabs.length > 1) moves.append(act('Split out of group', () => view.splitOut(workspace, id)));
  const target = el('select', { 'aria-label': 'Destination panel' });
  for (const group of leaves(workspace.state.tree)) {
    for (const other of group.tabs) if (other !== id) target.append(el('option', { value: other, text: get(other)?.title || other }));
  }
  const edge = el('select', { 'aria-label': 'Dock position' }, ['left', 'right', 'top', 'bottom', 'center'].map(value =>
    el('option', { value, text: value === 'center' ? 'Group as tabs' : 'Split ' + value })));
  views.append(el('h3', { text: 'Move' }), moves, el('label', { text: 'Next to panel' }, [target]), el('label', { text: 'Position' }, [edge]),
    el('button.btn', { text: 'Move panel', disabled: !target.options.length,
      onclick: () => { workspace.move(id, target.value, edge.value); dialog.close(); } }));
}
