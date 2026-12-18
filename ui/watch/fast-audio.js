// The fast mode's sound: an AudioWorklet that plays decoded Opus from a
// small ring. It waits until TARGET ms are in hand before it starts, and
// throws away the oldest sound when more than LIMIT ms pile up, so the
// sound stays as close to the picture as the network lets it.

const TARGET = 0.03;
const LIMIT = 0.12;

class FastAudio extends AudioWorkletProcessor {
  constructor() {
    super();
    this.size = sampleRate;
    this.ring = [new Float32Array(this.size), new Float32Array(this.size)];
    this.read = 0;
    this.write = 0;
    this.started = false;
    this.told = 0;
    this.port.onmessage = (e) => this.take(e.data);
  }

  fill() {
    return (this.write - this.read + this.size) % this.size;
  }

  take({ planes, frames }) {
    for (let i = 0; i < frames; i++) {
      for (let c = 0; c < 2; c++) this.ring[c][this.write] = (planes[c] || planes[0])[i];
      this.write = (this.write + 1) % this.size;
    }
    const over = this.fill() - Math.round(LIMIT * sampleRate);
    if (over > 0) this.read = (this.read + over + Math.round(TARGET * sampleRate)) % this.size;
  }

  process(_, outputs) {
    const out = outputs[0];
    const n = out[0].length;
    if (!this.started && this.fill() < TARGET * sampleRate) return true;
    this.started = this.fill() >= n;
    for (let i = 0; i < n; i++) {
      for (let c = 0; c < out.length; c++) out[c][i] = this.started ? this.ring[c % 2][this.read] : 0;
      if (this.started) this.read = (this.read + 1) % this.size;
    }
    if (++this.told % 64 === 0) this.port.postMessage(this.fill() / sampleRate);
    return true;
  }
}

registerProcessor("gmx-fast-audio", FastAudio);
