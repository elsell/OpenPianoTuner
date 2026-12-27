// Newer versions of the app. The service worker keeps the app on this device and fetches a newer one in the background, which then waits:
// loading the page again isn't enough for it to take over. So this window lets it, and starts again, but only while nobody is at work.
import { isListening } from './device.ts';
import { sheets } from './route.ts';
import { cameBack } from './sign-in.ts';

const MINUTE = 60_000;
/** How often an open window looks for a newer version. */
const LOOK = 60 * MINUTE;
/** After this long without a touch, whoever was here has stopped. Everything they did is saved by then. */
const REST = 30 * MINUTE;

let touched = 0;
let asked = false;

/** Nobody touched anything since the app opened, or not for a long time, and it doesn't listen, and nothing is half filled in. */
const isAtRest = () => !cameBack && !isListening() && !sheets.value.length
  && !document.activeElement?.matches('input, textarea, select') // words-ok: a selector
  && (!touched || Date.now() - touched > REST);

export async function keepUpToDate() {
  for (const kind of ['pointerdown', 'keydown', 'wheel']) addEventListener(kind, () => { touched = Date.now(); }, { capture: true, passive: true });
  const worker = navigator.serviceWorker;
  // the very first one takes over too, and changes nothing
  worker.addEventListener('controllerchange', () => { if (asked) location.reload(); });
  const kept = await worker.register('./sw.js');
  const move = () => {
    if (!kept.waiting || !kept.active || !isAtRest()) return;
    asked = true;
    kept.waiting.postMessage('takeOver');
  };
  let looked = Date.now();
  const look = () => {
    looked = Date.now();
    void kept.update().catch(() => {}); // no connection: later
  };
  kept.addEventListener('updatefound', () => kept.installing?.addEventListener('statechange', move));
  document.addEventListener('visibilitychange', () => { if (!document.hidden && Date.now() - looked > MINUTE) look(); });
  setInterval(() => {
    if (Date.now() - looked > LOOK) look();
    move();
  }, MINUTE);
  move();
}
