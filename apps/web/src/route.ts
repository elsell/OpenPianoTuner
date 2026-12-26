// Where we are lives in the address: #/tab/sheet/sheet. Back closes a sheet, and a link opens a screen.
import { computed, ref, watch } from 'vue';
import type { Pack, Screen, ScreenId } from './generated/contract.ts';
import file from './generated/screens.json';
import { toCore } from './live.ts';

const pack = file as unknown as Pack;
export const { start, tabs } = pack.app;
export const screens = Object.fromEntries(pack.screens.map(s => [s.id, s])) as Record<ScreenId, Screen>;
const isTab = (id: string) => tabs.some(t => t.screen === id);

function read(): ScreenId[] {
  const ids = location.hash.replace(/^#\/?/, '').split('/').filter((id): id is ScreenId => id in screens);
  const tab = ids.find(isTab) ?? start;
  return [tab, ...new Set(ids.filter(id => !isTab(id)))];
}
const write = (p: ScreenId[]) => `#/${p.join('/')}`;

const path = ref<ScreenId[]>(read());
/** How many entries of the browser's history are ours to go back through. */
let depth: number = history.state?.depth ?? 0;
history.replaceState({ depth }, '', write(path.value));

export const tab = computed(() => path.value[0]!);
export const sheets = computed(() => path.value.slice(1));
export const link = (id: ScreenId) => write([id]);

function go(next: ScreenId[]) {
  if (write(next) === write(path.value)) return;
  path.value = next;
  history.pushState({ depth: ++depth }, '', write(next));
}
export const show = (id: ScreenId) => go([id]);
export function open(id: ScreenId) {
  if (isTab(id)) return show(id);
  const at = path.value.indexOf(id);
  if (at < 0) go([...path.value, id]);
  else close(path.value.length - 1 - at); // it is under the others
}
/** Closes this many sheets: back in history when we came that way, so back never reopens them. */
export function close(count = 1) {
  const n = Math.min(count, path.value.length - 1);
  if (!n) return;
  if (depth >= n) history.go(-n);
  else {
    path.value = path.value.slice(0, -n);
    history.replaceState({ depth }, '', write(path.value));
  }
}

addEventListener('popstate', () => {
  depth = history.state?.depth ?? 0;
  path.value = read();
  history.replaceState({ depth }, '', write(path.value));
});

// ---- the core knows which screen is open too ----
let known: ScreenId[] = [];
let echoes = 0;
let quiet = 0;
const act = (action: object) => toCore({ do: 'act', action: JSON.stringify(action) });

export function follow() {
  watch(tab, t => act({ do: 'app.tab', tab: t }), { immediate: true });
  watch(sheets, now => {
    while (known.some((id, i) => id !== now[i])) {
      known.pop();
      echoes++;
      act({ do: 'app.close' });
    }
    for (const id of now.slice(known.length)) {
      known.push(id);
      act({ do: 'app.open', screen: id });
    }
    clearTimeout(quiet);
    quiet = window.setTimeout(() => (echoes = 0), 400);
  }, { immediate: true });
}
export function coreOpens(id: ScreenId) {
  if (!isTab(id) && !known.includes(id)) known = [...known, id];
  open(id);
}
export function coreCloses() {
  if (echoes) return void echoes--; // its answer to a sheet we closed
  known = known.slice(0, -1);
  close();
}
