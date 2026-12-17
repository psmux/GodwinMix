import * as model from '../shell/dock-model.js';
import { Workspace } from '../shell/dock.js';
import { registerElement } from '../shell/registry.js';
import { NARROW } from '../shell/phone-mode.js';

/**
 * Maximise, full screen, a panel's own window, dragging by a tab and the
 * keyboard moves, on a real workspace in this page. Four probe panels stand in
 * for any panel, a plugin's included: the dock treats them all the same way.
 */
export async function dockPanelTests(test, eq, ok) {
  const view = await import('../shell/dock-view.js');
  // The page's dock stylesheet, which this harness page does not link.
  const sheet = document.createElement('link');
  sheet.rel = 'stylesheet'; sheet.href = '../themes/dock.css';
  await new Promise(r => { sheet.onload = sheet.onerror = r; document.head.append(sheet); });
  const real = window.matchMedia;
  window.matchMedia = (q) => q === NARROW ? { matches: false, media: q, addEventListener() {}, removeEventListener() {} } : real.call(window, q);
  for (const id of ['a', 'b', 'c', 'd']) {
    class Probe extends HTMLElement {
      static get panel() { return { id: 'test/pp-' + id, title: 'Probe ' + id.toUpperCase(), slots: ['main'] }; }
    }
    registerElement(Probe);
  }
  const [A, B, C, D] = ['a', 'b', 'c', 'd'].map(x => 'test/pp-' + x);
  const saved = localStorage.getItem(model.KEY);
  const opened = [];
  const realOpen = window.open;
  window.open = (url, name) => { const w = { url, name, closed: false, close() { this.closed = true; } }; opened.push(w); return w; };
  /** A desk sized workspace: A on the left, B with C and D as tabs on the right. */
  function make() {
    const host = document.createElement('div');
    Object.assign(host.style, { position: 'fixed', left: '0', top: '0', width: '1200px', height: '700px', display: 'grid' });
    host.style.gridTemplateRows = 'auto 1fr';
    document.body.append(host);
    const workspace = new Workspace(host, {}, {});
    workspace.root.style.height = '660px';
    workspace.state = { tree: { axis: 'x', ratio: .4, a: model.leaf([A]), b: model.leaf([B, C, D]) }, hidden: [], popped: [], max: null };
    workspace.render();
    return { host, workspace };
  }
  const done = ({ host, workspace }) => { workspace.destroy(); host.remove(); };
  const shape = tree => JSON.stringify(tree);
  const pointer = (type, target, x, y) => target.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 7, button: 0, buttons: type === 'pointerup' ? 0 : 1, clientX: x, clientY: y }));
  const middle = node => { const r = node.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; };

  try {
    test('maximise fills the workspace and restore gives back the exact layout', () => {
      const t = make();
      try {
        const before = shape(t.workspace.state.tree);
        view.maximise(t.workspace, C);
        const frame = t.workspace.frames.get(C).element;
        ok(t.workspace.root.classList.contains('dock-maxed'));
        ok(frame.classList.contains('dock-max'));
        eq(Math.round(frame.getBoundingClientRect().width), t.workspace.root.clientWidth);
        eq(getComputedStyle(t.workspace.frames.get(A).element).display, 'none');
        eq(frame.querySelector('[aria-pressed]').getAttribute('aria-pressed'), 'true');
        eq(JSON.parse(localStorage.getItem(model.KEY)).max, C);
        view.restore(t.workspace);
        ok(!t.workspace.root.classList.contains('dock-maxed'));
        eq(shape(t.workspace.state.tree), before.replace(`"active":"${B}"`, `"active":"${C}"`));
        ok(getComputedStyle(t.workspace.frames.get(A).element).display !== 'none');
      } finally { done(t); }
    });

    test('Esc typed in a text field inside a maximised panel stays with the field', () => {
      const t = make();
      try {
        view.maximise(t.workspace, A);
        const input = document.createElement('input');
        t.workspace.frames.get(A).made.node.append(input);
        input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
        eq(t.workspace.state.max, A);
      } finally { done(t); }
    });

    // The Esc above and a double click both go through the module's lazy
    // import, so they land a microtask or two later.
    {
      const t = make();
      view.maximise(t.workspace, A);
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
      await new Promise(r => setTimeout(r, 30));
      test('Esc on the page leaves maximised', () => eq(t.workspace.state.max, null));
      t.workspace.frames.get(B).element.querySelector('.dock-handle').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
      await new Promise(r => setTimeout(r, 30));
      test('a double click on a panel title maximises it', () => eq(t.workspace.state.max, B));
      t.workspace.frames.get(B).element.querySelector('.dock-handle').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
      await new Promise(r => setTimeout(r, 30));
      test('and a second double click restores it', () => eq(t.workspace.state.max, null));
      const tab = [...t.workspace.frames.get(B).tabs.children].find(x => x.textContent === 'Probe D');
      tab.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }));
      await new Promise(r => setTimeout(r, 30));
      test('a double click on a tab maximises that tab\'s panel', () => {
        eq(t.workspace.state.max, D);
        ok(t.workspace.frames.get(D).element.classList.contains('dock-max'));
      });
      done(t);
    }

    test('full screen maximises the panel over the page and leaving puts back what was there', () => {
      const t = make();
      try {
        const before = shape(t.workspace.state.tree);
        view.fullscreen(t.workspace, A);
        ok(t.workspace.full);
        ok(t.workspace.root.classList.contains('dock-full'));
        const r = t.workspace.frames.get(A).element.getBoundingClientRect();
        eq([r.left, r.top, Math.round(r.width), Math.round(r.height)], [0, 0, innerWidth, innerHeight]);
        view.leave(t.workspace);
        ok(!t.workspace.full);
        ok(!t.workspace.root.classList.contains('dock-full'));
        eq(t.workspace.state.max, null);
        eq(shape(t.workspace.state.tree), before);
        // From maximised, leaving full screen goes back to maximised.
        view.maximise(t.workspace, C);
        view.fullscreen(t.workspace, A);
        view.leave(t.workspace);
        eq(t.workspace.state.max, C);
      } finally { done(t); }
    });

    test('a panel popped out leaves the layout, is remembered, and comes back to its place', () => {
      const t = make();
      try {
        const before = shape(t.workspace.state.tree);
        opened.length = 0;
        view.popOut(t.workspace, C);
        eq(opened.length, 1);
        ok(opened[0].url.includes('?panel=' + encodeURIComponent(C)));
        ok(!model.leaves(t.workspace.state.tree).some(g => g.tabs.includes(C)));
        ok(!t.workspace.frames.has(C));
        eq(JSON.parse(localStorage.getItem(model.KEY)).popped.map(p => p.id), [C]);
        // A panel added later is not put back in the tree while its window is open.
        model.adopt(t.workspace.state, [{ id: C, slots: ['main'] }]);
        ok(!model.leaves(t.workspace.state.tree).some(g => g.tabs.includes(C)));
        window.dispatchEvent(new CustomEvent('gmx-panel-closed', { detail: C }));
        eq(t.workspace.state.popped, []);
        eq(model.leaves(t.workspace.state.tree)[1].tabs, [B, C, D]);
        eq(shape(t.workspace.state.tree), before.replace(`"active":"${B}"`, `"active":"${C}"`));
        ok(opened[0].closed);
        // A panel alone in its split goes back to the same side.
        view.popOut(t.workspace, A);
        eq(shape(t.workspace.state.tree), shape(model.leaf([B, C, D])).replace(`"active":"${B}"`, `"active":"${C}"`));
        view.dockBack(t.workspace, A);
        eq(t.workspace.state.tree.axis, 'x');
        eq(t.workspace.state.tree.a.tabs, [A]);
        eq(t.workspace.state.tree.ratio, .4);
      } finally { done(t); }
    });

    {
      const t = make();
      view.popOut(t.workspace, D);
      const other = new BroadcastChannel('gmx-dock');
      other.postMessage({ closed: D });
      await new Promise(r => setTimeout(r, 80));
      test('a panel window closing in a browser tells the main window over a BroadcastChannel', () => {
        eq(t.workspace.state.popped, []);
        ok(model.leaves(t.workspace.state.tree).some(g => g.tabs.includes(D)));
      });
      other.close();
      done(t);
    }

    test('the saved layout keeps what is maximised and what is in its own window across a restart', () => {
      const t = make();
      let again;
      try {
        view.popOut(t.workspace, D);
        view.maximise(t.workspace, A);
        const tree = shape(t.workspace.state.tree);
        done(t);
        const host = document.createElement('div'); document.body.append(host);
        again = { host, workspace: new Workspace(host, {}, {}) };
        eq(shape(again.workspace.state.tree), tree);
        eq(again.workspace.state.max, A);
        eq(again.workspace.state.popped.map(p => p.id), [D]);
        again.workspace.sync();
        ok(!model.leaves(again.workspace.state.tree).some(g => g.tabs.includes(D)));
      } finally { if (again) { again.workspace.state.popped = []; done(again); } }
    });

    test('a panel window page shows that one panel, without the toolbar, and saves nothing', () => {
      const keep = location.href, before = localStorage.getItem(model.KEY);
      history.replaceState(null, '', '?panel=' + encodeURIComponent(B));
      const host = document.createElement('gmx-solo-test');
      document.body.append(host);
      const workspace = new Workspace(host, {}, {});
      try {
        workspace.sync();
        eq([...workspace.frames.keys()], [B]);
        ok(host.classList.contains('dock-solo'));
        eq(localStorage.getItem(model.KEY), before);
      } finally { history.replaceState(null, '', keep); workspace.destroy(); host.remove(); }
    });

    test('a tab dragged out of its group splits beside it, and dragged back joins it again', () => {
      const t = make();
      try {
        const group = t.workspace.frames.get(B);
        const tab = [...group.tabs.children].find(x => x.textContent === 'Probe C');
        const [x, y] = middle(tab);
        const r = group.element.getBoundingClientRect();
        pointer('pointerdown', tab, x, y);
        pointer('pointermove', window, x + 20, y + 20);
        // The bottom edge of its own group.
        pointer('pointerup', window, r.left + r.width / 2, r.bottom - 40);
        const right = t.workspace.state.tree.b;
        eq(right.axis, 'y');
        eq(right.a.tabs, [B, D]);
        eq(right.b.tabs, [C]);
        // And back: C's title onto the middle of the B and D group.
        const handle = t.workspace.frames.get(C).element.querySelector('.dock-handle');
        const [hx, hy] = middle(handle);
        const [gx, gy] = middle(t.workspace.frames.get(B).element);
        pointer('pointerdown', handle, hx, hy);
        pointer('pointermove', window, hx, hy - 30);
        pointer('pointerup', window, gx, gy);
        eq(model.leaves(t.workspace.state.tree).map(g => g.tabs), [[A], [B, D, C]]);
      } finally { done(t); }
    });

    test('a tab dropped on the edge of the workspace takes that whole side, and a short drag is a click', () => {
      const t = make();
      try {
        const tab = [...t.workspace.frames.get(B).tabs.children].find(x => x.textContent === 'Probe D');
        const [x, y] = middle(tab);
        const root = t.workspace.root.getBoundingClientRect();
        pointer('pointerdown', tab, x, y);
        pointer('pointermove', window, x - 40, y);
        pointer('pointerup', window, root.left + 4, root.top + root.height / 2);
        eq(t.workspace.state.tree.a.tabs, [D]);
        eq(model.leaves(t.workspace.state.tree.b).map(g => g.tabs), [[A], [B, C]]);
        const tab2 = [...t.workspace.frames.get(B).tabs.children].find(x => x.textContent === 'Probe C');
        const [x2, y2] = middle(tab2);
        const tree = shape(t.workspace.state.tree);
        pointer('pointerdown', tab2, x2, y2);
        pointer('pointerup', window, x2 + 2, y2);
        eq(shape(t.workspace.state.tree), tree);
        // Every tab and title shows a grip.
        ok(getComputedStyle(tab2, '::before').content.includes('⠿'));
      } finally { done(t); }
    });

    test('the keyboard moves: right into the next group, at the edge out to that side, and split out of a group', () => {
      const t = make();
      try {
        view.nudge(t.workspace, A, 'right');
        eq(model.leaves(t.workspace.state.tree).map(g => g.tabs), [[B, C, D, A]]);
        view.nudge(t.workspace, A, 'up');
        eq(t.workspace.state.tree.axis, 'y');
        eq(t.workspace.state.tree.a.tabs, [A]);
        view.splitOut(t.workspace, C);
        eq(t.workspace.state.tree.b.axis, 'x');
        eq(t.workspace.state.tree.b.b.tabs, [C]);
        view.nudge(t.workspace, C, 'left');
        eq(t.workspace.state.tree.b.tabs, [B, D, C]);
      } finally { done(t); }
    });

    test('resizing a split still works and is saved', () => {
      const t = make();
      try {
        const splitter = t.workspace.root.querySelector('.dock-splitter');
        splitter.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
        eq(Math.round(JSON.parse(localStorage.getItem(model.KEY)).tree.ratio * 1000), 425);
      } finally { done(t); }
    });
  } finally {
    window.matchMedia = real;
    window.open = realOpen;
    sheet.remove();
    if (saved === null) localStorage.removeItem(model.KEY); else localStorage.setItem(model.KEY, saved);
  }
}
