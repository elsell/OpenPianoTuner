// The window's side of the core: live values, pictures and touches. Only what reads a value is drawn again when it changes.
import { ref, shallowReactive } from 'vue';
import { cameBack, home, signIn } from './sign-in.ts'; // first: it puts the address right before route.ts reads it
import type { ActionCall, Bind, FixedOption, LiveState, Named, Option, Wording } from './generated/contract.ts';
import * as device from './device.ts';
import { imagesKept, takePhoto } from './images.ts';
import { show as showPicture } from './drawings.ts';
import type { Effect, FromCore, Question, ToCore, Trouble } from './messages.ts';
import * as route from './route.ts';
import { named, speak } from './words.ts';

export const live = shallowReactive({}) as LiveState;
/** The first values are in, so there is something to show. */
export const ready = ref(false);
export const trouble = ref<Trouble>();
/** What the core asks now. */
export const question = ref<Question>();
/** Any way out of the dialog but its own button is a no. */
export function answer(yes: boolean) {
  if (!question.value) return;
  question.value = undefined;
  act({ do: 'app.answer' }, { yes });
}

const isBind = (p: unknown): p is Bind => typeof p === 'object' && p !== null && 'state' in p;
const isNamed = (p: unknown): p is Named => typeof p === 'object' && p !== null && 'text' in p;

/** A property as it is now, whether the screen wrote it or bound it to live state. */
export function read(p: Wording): string;
export function read<T>(p: Bind | T): T;
export function read<T>(p: Bind | Named | T): T | string {
  if (isNamed(p)) return named(p);
  if (!isBind(p)) return p;
  const v = live[p.state];
  return (p.not ? !v : v) as T;
}
export const optionsOf = (p: Bind | FixedOption[]): Option[] => (isBind(p) ? read<Option[]>(p) ?? [] : p.map(o => ({ id: o.id, title: named(o.title), detail: o.detail && named(o.detail) })));
export const visible = (node: { visible?: Bind }) => !node.visible || !!read<unknown>(node.visible);

let worker: Worker | undefined;
export const toCore = (message: ToCore, move: Transferable[] = []) => worker?.postMessage(message, move);

export function act(action: ActionCall | undefined, more?: Record<string, unknown>) {
  if (action) toCore({ do: 'act', action: JSON.stringify({ ...action, ...more }) });
}

function perform(e: Effect): void {
  switch (e.do) {
    case 'startMic': return void device.startMic();
    case 'stopMic': return device.stopMic();
    case 'play': return device.play(e.samples, e.rate);
    case 'stopSound': return device.stopSound();
    case 'knock': return device.knock();
    case 'open': return route.coreOpens(e.screen);
    case 'close': return route.coreCloses();
    case 'back': return route.coreGoesBack();
    case 'reach': return device.reach(e);
    case 'showTab': return route.show(e.screen);
    case 'share': return void device.share(e);
    case 'takePhoto': return takePhoto(e.camera);
    case 'pickFile': return device.pickFile();
    case 'ask': question.value = e; return;
    case 'stayAwake': return void device.stayAwake(e.on);
    case 'signIn': return signIn(e.page);
    default: return e satisfies never;
  }
}

let waiting = false;
let kept = false;
function hear(m: FromCore) {
  if (m.do === 'tick') {
    waiting = false;
    if (m.words) speak(m.words);
    if (m.screens) route.renew(m.screens);
    if (m.state) Object.assign(live, m.state);
    ready.value = true;
    for (const p of m.pictures) showPicture(p);
    m.effects.forEach(perform);
  } else if (m.do === 'saved') {
    // Ask once for storage the browser won't clear on its own.
    if (!kept) void navigator.storage?.persist?.();
    kept = true;
    if (m.pictures) imagesKept.value++;
  } else trouble.value = m.what;
}

/** One tick for each frame shown, at most about 60 a second, and never a second one before the first is answered. */
let last = 0;
function frame(now: number) {
  if (trouble.value !== 'broken' && trouble.value !== 'elsewhere') requestAnimationFrame(frame);
  if (waiting || now - last < 14) return;
  last = now;
  waiting = true;
  toCore({ do: 'frame' });
}

/** Two tabs can't both run the core. This one starts again as the one that does. */
export function takeOver() {
  sessionStorage.setItem('takeOver', 'yes');
  location.reload();
}

export function startCore() {
  const takeOver = sessionStorage.getItem('takeOver') !== null;
  sessionStorage.removeItem('takeOver');
  worker = new Worker(new URL('./core.worker.ts', import.meta.url), { type: 'module' });
  worker.onmessage = (e: MessageEvent<FromCore>) => hear(e.data);
  worker.onerror = e => { console.error(e.message); trouble.value = 'broken'; };
  toCore({
    // words-ok: the name of the app, the same in every language
    do: 'start', app: `Open Piano Tuner ${__VERSION__}`, minutesFromUtc: -new Date().getTimezoneOffset(),
    clock24: Intl.DateTimeFormat(undefined, { hour: 'numeric' }).resolvedOptions().hourCycle?.startsWith('h2') ?? false, languages: [...navigator.languages], camera: matchMedia('(pointer: coarse)').matches, back: home, takeOver,
  });
  addEventListener('languagechange', () => toCore({ do: 'languages', languages: [...navigator.languages] }));
  if (cameBack) toCore({ do: 'cameBack', address: cameBack });
  requestAnimationFrame(frame);
}
