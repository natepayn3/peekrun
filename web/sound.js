// What plays Peek Run's sound in a browser, on the browser's own sound thread: the game posts it what it has mixed, a frame's worth at a
// time (left and right by turns), and this plays it out in order. If more than a fifth of a second is ever waiting (the game was held up,
// then caught up), the oldest goes: what is heard is never further behind the game than that.
class PeekSound extends AudioWorkletProcessor {
  constructor() {
    super();
    this.waiting = [];
    this.at = 0;
    this.have = 0;
    this.port.onmessage = (e) => {
      this.waiting.push(e.data);
      this.have += e.data.length / 2;
      const most = sampleRate * 0.2;
      while (this.have > most && this.waiting.length > 1) {
        this.have -= (this.waiting.shift().length - this.at) / 2;
        this.at = 0;
      }
    };
  }
  process(inputs, outputs) {
    const left = outputs[0][0], right = outputs[0][1] || left;
    for (let i = 0; i < left.length; i++) {
      const piece = this.waiting[0];
      if (!piece) break;
      left[i] = piece[this.at];
      right[i] = piece[this.at + 1];
      this.at += 2;
      this.have -= 1;
      if (this.at >= piece.length) {
        this.waiting.shift();
        this.at = 0;
      }
    }
    return true;
  }
}
registerProcessor("peek-sound", PeekSound);
