// Runs on the audio thread. Gathers the microphone's sound and hands it straight to the core's worker.
const SIZE = 512;

class Hear extends AudioWorkletProcessor {
  constructor() {
    super();
    this.block = new Float32Array(SIZE);
    this.filled = 0;
    this.to = undefined;
    this.done = false;
    // First the way to the worker, and at the end nothing, so the browser can let go of this.
    this.port.onmessage = e => { this.to = e.data ?? undefined; this.done = !e.data; };
  }
  process([input]) {
    if (this.done) return false;
    const sound = input?.[0];
    if (!sound || !this.to) return true;
    let at = 0;
    while (at < sound.length) {
      const n = Math.min(sound.length - at, SIZE - this.filled);
      this.block.set(sound.subarray(at, at + n), this.filled);
      at += n;
      this.filled += n;
      if (this.filled === SIZE) {
        this.to.postMessage(this.block, [this.block.buffer]);
        this.block = new Float32Array(SIZE);
        this.filled = 0;
      }
    }
    return true;
  }
}
registerProcessor('hear', Hear);
