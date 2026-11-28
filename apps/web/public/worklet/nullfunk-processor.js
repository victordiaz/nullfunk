/**
 * NULLFUNK NF-01 AudioWorkletProcessor
 * Lock-free stereo ring buffer fed by main-thread NullfunkWasm.render_stereo()
 * via MessagePort — zero SharedArrayBuffer / COOP header requirements.
 */
class NullfunkProcessor extends AudioWorkletProcessor {
  constructor() {
    super();
    this.capacity = 16384; // stereo frames (~370ms @ 44.1kHz)
    this.left = new Float32Array(this.capacity);
    this.right = new Float32Array(this.capacity);
    this.readIdx = 0;
    this.writeIdx = 0;
    this.available = 0;
    this.lowWater = 3072;
    this.requestPending = false;

    this.port.onmessage = (event) => {
      const msg = event.data;
      if (!msg) return;
      if (msg.type === 'clear') {
        this.readIdx = 0;
        this.writeIdx = 0;
        this.available = 0;
        this.requestPending = false;
        return;
      }
      if (msg.type === 'pcm' && msg.buffer instanceof Float32Array) {
        const interleaved = msg.buffer;
        const frames = interleaved.length >> 1;
        for (let i = 0; i < frames; i++) {
          if (this.available >= this.capacity) break;
          this.left[this.writeIdx] = interleaved[i * 2];
          this.right[this.writeIdx] = interleaved[i * 2 + 1];
          this.writeIdx = (this.writeIdx + 1) % this.capacity;
          this.available++;
        }
        this.requestPending = false;
      }
    };
  }

  process(_inputs, outputs) {
    const output = outputs[0];
    if (!output || output.length === 0) return true;
    const outL = output[0];
    const outR = output[1] || output[0];
    const frames = outL.length;

    for (let i = 0; i < frames; i++) {
      if (this.available > 0) {
        outL[i] = this.left[this.readIdx];
        outR[i] = this.right[this.readIdx];
        this.readIdx = (this.readIdx + 1) % this.capacity;
        this.available--;
      } else {
        outL[i] = 0;
        outR[i] = 0;
      }
    }

    if (this.available < this.lowWater && !this.requestPending) {
      this.requestPending = true;
      this.port.postMessage({ type: 'need', available: this.available });
    }
    return true;
  }
}

registerProcessor('nullfunk-processor', NullfunkProcessor);
