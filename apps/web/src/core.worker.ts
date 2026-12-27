// The core, off the main thread. Sound comes straight from the audio thread, touches from the window.
import load, { Core } from './wasm/core.js';
import type { DrawingName } from './generated/contract.ts';
import type { Effect, FromCore, Picture, ToCore } from './messages.ts';
import * as records from './records.ts';

type Request = { id: number; method: string; url: string; headers: Record<string, string>; body: Uint8Array<ArrayBuffer> };
type Tick = { words?: string; screens?: string; state?: string; pictures: Picture[]; effects: (Effect | { do: 'save' } & records.Saved | { do: 'delete'; key: string } | { do: 'load'; key: string } | { do: 'fetch' } & Request)[] };

let core: Core | undefined;
let lastTick = 0;
const early: ToCore[] = [];
const sent = new Map<DrawingName, Picture>();

const tell = (message: FromCore, move: Transferable[] = []) => postMessage(message, { transfer: move });

/** Anything the core throws has left it in an unknown state, so it is not called again. */
function guard<T>(work: () => T): T | undefined {
  try {
    return work();
  } catch (e) {
    console.error(e);
    core = undefined;
    tell({ do: 'trouble', what: 'broken' });
  }
}

const same = (a: Picture | undefined, b: Picture) =>
  a?.strokes.length === b.strokes.length && a.strokes.every((v, i) => v === b.strokes[i]) && a.words.length === b.words.length && a.words.every((w, i) => w === b.words[i]);

/** Asks a server for the core, and always answers it. */
async function ask({ id, method, url, headers, body }: Request) {
  let status: number | undefined, answer = new Uint8Array();
  try {
    const r = await fetch(url, { method, headers, body: body.length ? body : undefined, credentials: 'omit', redirect: 'error', cache: 'no-store' });
    answer = new Uint8Array(await r.arrayBuffer());
    status = r.status;
  } catch { /* no connection: the core tries again by itself */ }
  if (core) guard(() => core!.answered(id, status, answer));
}

function tick() {
  if (!core) return;
  lastTick = performance.now();
  const t = guard(() => core!.tick(Date.now()) as Tick);
  if (!t) return;
  const effects: Effect[] = [];
  let leave: Effect | undefined;
  const changes: records.Change[] = [];
  for (const e of t.effects) {
    if (e.do === 'save') changes.push({ key: e.key, text: e.text, blob: e.blob });
    else if (e.do === 'delete') changes.push({ key: e.key });
    else if (e.do === 'load') void records.read(e.key).catch(() => undefined).then(r => { if (core) guard(() => core!.loaded(e.key, r?.blob)); });
    else if (e.do === 'fetch') void ask(e);
    else if (e.do === 'signIn') leave = e;
    else effects.push(e);
  }
  if (changes.length) records.write(changes).then(() => {
    tell({ do: 'saved', pictures: changes.some(c => 'text' in c && c.key.startsWith(records.PICTURES)) });
    // signing in leaves the page, so it waits until what the core needs afterwards is saved
    if (leave) tell({ do: 'tick', pictures: [], effects: [leave] });
  }, e => { console.error(e); tell({ do: 'trouble', what: 'unsaved' }); });
  const pictures = t.pictures.filter(p => !same(sent.get(p.drawing), p));
  for (const p of pictures) sent.set(p.drawing, p);
  tell({ do: 'tick', words: t.words === undefined ? undefined : JSON.parse(t.words), screens: t.screens === undefined ? undefined : JSON.parse(t.screens), state: t.state === undefined ? undefined : JSON.parse(t.state), pictures, effects });
}

async function start(m: ToCore & { do: 'start' }) {
  if (!(await holdPianos(m.takeOver))) return tell({ do: 'trouble', what: 'elsewhere' });
  try {
    await records.moveIn();
    const [saved] = await Promise.all([records.readAll(), load()]);
    core = new Core(m.app, m.minutesFromUtc, m.clock24, m.languages, m.camera, m.back);
    core.restore(saved);
  } catch (e) {
    console.error(e);
    core = undefined;
    return tell({ do: 'trouble', what: 'broken' });
  }
  tellNetwork();
  void findHome();
  for (const w of early.splice(0)) take(w);
  tick();
  // A hidden window sends no frames. The core still has to hear and save.
  setInterval(() => { if (performance.now() - lastTick > 200) tick(); }, 250);
}

/** A server that hands out this app says at the same address where to sign in there. Elsewhere, or without a connection, nothing comes of it. */
async function findHome() {
  try {
    const r = await fetch('/.well-known/openid-configuration', { credentials: 'omit', redirect: 'error', cache: 'no-store' });
    if (r.ok && (await r.json()).token_endpoint && core) guard(() => core!.atHome(location.host));
  } catch { /* the app is on its own */ }
}

/** Only some browsers say what the connection is. The others are left to the person. */
function tellNetwork() {
  const line = (navigator as Navigator & { connection?: EventTarget & { type?: string } }).connection;
  if (!line?.type) return;
  const tell = () => { if (core) guard(() => core!.metered(line.type === 'cellular')); };
  line.addEventListener('change', tell);
  tell();
}

/** Two windows writing the same pianos would undo each other's work, so only one runs the core. */
function holdPianos(steal: boolean): Promise<boolean> {
  if (!navigator.locks) return Promise.resolve(true);
  return new Promise(done => {
    // by its old name, which a window with an older version asks for too
    navigator.locks.request(records.OLD, steal ? { steal } : { ifAvailable: true }, lock => {
      done(!!lock);
      return lock ? new Promise(() => {}) : undefined;
    }).catch(() => {
      core = undefined;
      tell({ do: 'trouble', what: 'elsewhere' });
    });
  });
}

function take(m: ToCore) {
  if (m.do === 'start') return void start(m);
  if (!core) return m.do === 'frame' ? undefined : void early.push(m);
  const c = core;
  switch (m.do) {
    case 'act': return void guard(() => c.act(m.action));
    case 'place':
      sent.delete(m.drawing);
      return void guard(() => c.place(m.drawing, m.width, m.height));
    case 'frame': return tick();
    case 'refuseScreens': return void guard(() => c.refuseScreens());
    case 'mic': return void guard(() => c.mic(m.mic));
    case 'languages': return void guard(() => c.languages(m.languages));
    case 'cameBack': return void guard(() => c.cameBack(m.address));
    case 'opened': return void guard(() => c.opened(new Uint8Array(m.data)));
    case 'soundEnded': return void guard(() => c.soundEnded());
    case 'photo': return void guard(() => c.photo(m.jpeg));
    case 'noPhoto': return void guard(() => c.noPhoto(false));
    case 'sound':
      m.port.onmessage = (e: MessageEvent<Float32Array>) => { if (core) guard(() => core!.hear(e.data, m.rate)); };
  }
}

addEventListener('message', (e: MessageEvent<ToCore>) => take(e.data));
