// The sound pad: a grid of short sounds under the audio desk. A click fires
// one into the programme (or its bus) through sfx.play; Stop all cuts every
// play. Import takes a wav, mp3, ogg, flac or m4a from this computer: it goes
// up to the media library and sfx.import makes a pad of it. Each pad's label,
// gain, bus and key are changed in a small form under the grid. Nothing here
// polls: a pad shows as playing for the length sfx.play answered.
import { el } from '../../shell/dom.js';
import { errorToast } from '../../shell/toast.js';

const ACCEPT = '.wav,.mp3,.ogg,.flac,.m4a,audio/*';
// Keys the page already answers (docs/reference/keyboard.md): a pad on one
// of them would take a scene as well as fire.
const TAKEN = new Set(['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ' ', 'f', 'F2', 'F10', 'F12', 'Delete', 'Enter', 'Escape', 'Tab', 'Backspace']);

function typing(e) {
  const t = e.target;
  return e.ctrlKey || e.metaKey || e.altKey || (t && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)));
}

export class SoundPads {
  constructor(client) {
    this.client = client;
    this.pads = [];
    this.timers = new Map();
    this.grid = el('div.sfx-grid');
    this.editing = el('div');
    this.file = el('input', { type: 'file', accept: ACCEPT, hidden: true, onchange: () => this.importFile() });
    this.node = el('div.sfx', {}, [
      el('div.row', {}, [el('strong', { text: 'Sound pad' }), el('span.grow'),
        el('button.btn.sm', { text: 'Import', title: 'Add a wav, mp3, ogg, flac or m4a as a pad', onclick: () => this.file.click() }),
        el('button.btn.sm', { text: 'Stop all', onclick: () => this.call('sfx.stop', {}, 'Stop all').then(() => this.clearPlaying()) })]),
      this.grid, this.editing, this.file,
    ]);
    this.onKey = e => {
      if (typing(e) || e.repeat) return;
      const pad = this.pads.find(p => p.hotkey && p.hotkey.toLowerCase() === e.key.toLowerCase());
      if (pad) { e.preventDefault(); this.fire(pad); }
    };
    document.addEventListener('keydown', this.onKey);
    this.load();
  }

  call(method, params, what) {
    return this.client.call(method, params).catch(e => { errorToast(e, what); throw e; });
  }

  async load() {
    try {
      const list = await this.client.call('sfx.list', {});
      this.pads = list.pads || [];
      this.draw();
    } catch (e) { errorToast(e, 'Sound pad'); }
  }

  draw() {
    this.grid.replaceChildren(...this.pads.map(p => this.button(p)));
    if (!this.pads.length) this.grid.append(el('p.sm.dim', { text: 'Import a short sound to make a pad.' }));
  }

  button(pad) {
    const key = pad.hotkey ? [el('span.sfx-key', { text: pad.hotkey })] : [];
    const b = el('button.btn.sfx-pad', { title: `${pad.label}${pad.bus ? ' on ' + pad.bus : ''}`, onclick: () => this.fire(pad),
      oncontextmenu: e => { e.preventDefault(); this.edit(pad); } }, [el('span.ellipsis', { text: pad.label }), ...key]);
    b.dataset.pad = pad.name;
    const edit = el('button.btn.sm.sfx-edit', { text: '…', 'aria-label': `Change ${pad.label}`, onclick: () => this.edit(pad) });
    return el('div.sfx-cell', {}, [b, edit]);
  }

  async fire(pad) {
    const play = await this.call('sfx.play', { name: pad.name }, pad.label).catch(() => null);
    if (!play) return;
    const b = this.grid.querySelector(`[data-pad="${CSS.escape(pad.name)}"]`);
    b?.classList.add('playing');
    clearTimeout(this.timers.get(play.id));
    this.timers.set(play.id, setTimeout(() => {
      this.timers.delete(play.id);
      if (![...this.timers.keys()].some(id => id.startsWith(pad.name + '-'))) b?.classList.remove('playing');
    }, play.duration_ms || 0));
  }

  clearPlaying() {
    for (const t of this.timers.values()) clearTimeout(t);
    this.timers.clear();
    this.grid.querySelectorAll('.playing').forEach(b => b.classList.remove('playing'));
  }

  async importFile() {
    const file = this.file.files?.[0];
    this.file.value = '';
    if (!file) return;
    try {
      const up = await this.client.upload(file.name, file);
      const label = file.name.replace(/\.[^.]+$/, '').replace(/[-_]+/g, ' ');
      await this.client.call('sfx.import', { path: up?.name || file.name, label });
      await this.load();
    } catch (e) { errorToast(e, 'Import sound'); }
  }

  edit(pad) {
    const label = el('input', { value: pad.label, 'aria-label': 'Label' });
    const gain = el('input', { type: 'number', min: '-60', max: '12', step: '1', value: String(pad.gain_db ?? 0), 'aria-label': 'Gain in dB' });
    const bus = el('select', { 'aria-label': 'Plays into' }, [el('option', { value: '', text: 'Programme' }),
      ...((this.client.state?.audio?.buses) || []).map(b => el('option', { value: b.id, text: b.name || b.id }))]);
    bus.value = pad.bus || '';
    const hotkey = el('input', { value: pad.hotkey || '', placeholder: 'Key', 'aria-label': 'Hotkey', size: '4',
      onkeydown: e => { if (e.key.length === 1 || /^F\d+$/.test(e.key)) { e.preventDefault(); hotkey.value = e.key; } } });
    const save = () => TAKEN.has(hotkey.value.length === 1 ? hotkey.value.toLowerCase() : hotkey.value)
      ? errorToast(new Error(`The page already uses ${hotkey.value === ' ' ? 'Space' : hotkey.value}. Pick a letter other than f, or F1, F3 to F9 or F11.`), 'Hotkey')
      : this.call('sfx.set', { name: pad.name, label: label.value, gain_db: Number(gain.value), bus: bus.value, hotkey: hotkey.value }, 'Save pad')
      .then(() => { this.editing.replaceChildren(); this.load(); }).catch(() => {});
    const remove = () => this.call('sfx.remove', { name: pad.name }, 'Remove pad').then(() => { this.editing.replaceChildren(); this.load(); }).catch(() => {});
    this.editing.replaceChildren(el('div.sfx-form.row.wrap', {}, [label, gain, el('span.sm.dim', { text: 'dB' }), bus, hotkey,
      el('button.btn.sm', { text: 'Save', onclick: save }), el('button.btn.sm', { text: 'Remove', onclick: remove }),
      el('button.btn.sm', { text: 'Close', onclick: () => this.editing.replaceChildren() })]));
  }

  drop() {
    document.removeEventListener('keydown', this.onKey);
    this.clearPlaying();
  }
}
