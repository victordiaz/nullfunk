// Button / knob clicks from Josh Comeau's "button-sounds" (MIT,
// https://buttons.joshwcomeau.com). The two MP3s used are self-hosted in
// public/sounds/ (the package's default CDN path does not resolve).
import { load, press, release, setPath } from 'button-sounds';

const KNOB = 'hi75-knob';
const BUTTON = 'raddy-medium';

let ready = false;
function init() {
  if (ready) return;
  ready = true;
  setPath(`${import.meta.env.BASE_URL}sounds/`);
  load(KNOB);
  load(BUTTON);
}

const jitter = () => 0.94 + Math.random() * 0.12;

export const sounds = {
  init,
  knobDetent(volume = 0.45) {
    init();
    press(KNOB, { volume, playbackRate: jitter() });
  },
  buttonDown() {
    init();
    press(BUTTON, { volume: 0.8, playbackRate: jitter() });
  },
  buttonUp() {
    init();
    release(BUTTON, { volume: 0.7, playbackRate: jitter() });
  },
};
