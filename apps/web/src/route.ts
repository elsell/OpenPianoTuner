// Where we are lives in the address: #/tab/page/sheet. Back leaves a page or closes a sheet, and a link opens a screen.
import { computed, ref, shallowReactive, watch } from 'vue';
import type { Pack, Screen, ScreenId } from './generated/contract.ts';
import file from './generated/screens.json';
import { toCore } from './live.ts';

const pack = file as unknown as Pack;
const { start, areas } = pack.app;
/** The link of an invitation, when the app was opened with one: https://…/#join=… */
const invitation = location.hash.startsWith('#join=') ? location.href : '';
const own = Object.fromEntries(pack.screens.map(s => [s.id, s])) as Record<ScreenId, Screen>;
export const screens = shallowReactive({ ...own });
let renewed = false;
/** Puts newer screens in place of the ones this app came with, or none. */
export function renew(newer: Screen[]) {
  renewed = newer.length > 0;
  Object.assign(screens, own, Object.fromEntries(newer.map(s => [s.id, s])));
}
/** Something couldn't be drawn. If newer screens are in use, they may be why. */
export const doubt = () => { if (renewed) toCore({ do: 'refuseScreens' }); };
const areaOf = (id: string) => areas.find(a => a.tabs.some(t => t.screen === id));
const isTab = (id: string) => !!areaOf(id);

function read(): ScreenId[] {
  const ids = location.hash.replace(/^#\/?/, '').split('/').filter((id): id is ScreenId => id in screens);
  const tab = ids.find(isTab) ?? start;
  return [tab, ...new Set(ids.filter(id => !isTab(id)))];
}
const write = (p: ScreenId[]) => `#/${p.join('/')}`;

const path = ref<ScreenId[]>(read());
/** How many entries of the browser's history are ours to go back through. */
let depth: number = history.state?.depth ?? 0;
/** Going back takes the browser a moment. Until it is there, `path` and `depth` already say where we are. */
let leaving = false;
history.replaceState({ depth }, '', write(path.value));

export const tab = computed(() => path.value[0]!);
/** The part of the app that the tab is in: its tabs, and the way out of it. */
export const area = computed(() => areaOf(tab.value)!);
/**
 * How many of the open screens stand in the tab's own place. Over an area that one leaves again, the tuning, each is a sheet, so that
 * what it was opened from stays where it is. And what a sheet opens stays in it.
 */
const inPlace = (p: ScreenId[]) => {
  const rest = p.slice(1), sheet = areaOf(p[0]!)!.leave ? 0 : rest.findIndex(id => screens[id].opensAs !== 'page');
  return sheet < 0 ? rest.length : sheet;
};
export const pages = computed(() => path.value.slice(1, 1 + inPlace(path.value)));
export const sheets = computed(() => path.value.slice(1 + inPlace(path.value)));
export const link = (id: ScreenId) => write([id]);

const push = () => history.pushState({ depth: ++depth }, '', write(path.value));
function go(next: ScreenId[]) {
  if (write(next) === write(path.value)) return;
  path.value = next;
  if (!leaving) push();
}
export const show = (id: ScreenId) => go([id]);
export function open(id: ScreenId) {
  if (isTab(id)) return show(id);
  const at = path.value.indexOf(id);
  if (at < 0) go([...path.value, id]);
  else close(path.value.length - 1 - at); // it is under the others
}
/** Goes back this many screens: back in history when we came that way, so back never reopens them. */
export function close(count = 1) {
  const n = Math.min(count, path.value.length - 1);
  if (!n) return;
  path.value = path.value.slice(0, -n);
  if (depth < n) return history.replaceState({ depth }, '', write(path.value));
  depth -= n;
  if (!leaving) history.go(-n);
  leaving = true;
}

addEventListener('popstate', () => {
  const here = history.state?.depth ?? 0;
  if (leaving && here > depth) return history.go(depth - here); // more was closed on the way
  depth = here;
  if (leaving) {
    leaving = false;
    if (location.hash !== write(path.value)) push(); // something was opened on the way
  } else {
    path.value = read();
    history.replaceState({ depth }, '', write(path.value));
  }
});

// ---- the core knows which screen is open too ----
let known: { id: ScreenId; sheet: boolean }[] = [];
let echoes = 0;
/** Screens the core was told of. It answers by opening them, which may come after they were closed again. */
let told: ScreenId[] = [];
let quiet = 0;
const act = (action: object) => toCore({ do: 'act', action: JSON.stringify(action) });

export function follow() {
  watch(tab, t => act({ do: 'app.tab', tab: t }), { immediate: true });
  watch(path, now => {
    const open = now.slice(1), places = inPlace(now);
    while (known.some((k, i) => k.id !== open[i])) {
      if (!known.pop()!.sheet) continue; // the core has nothing to end for a page
      echoes++;
      act({ do: 'app.close' });
    }
    for (const [i, id] of open.entries()) {
      if (i < known.length) continue;
      known.push({ id, sheet: i >= places });
      told.push(id);
      act({ do: 'app.open', screen: id });
    }
    clearTimeout(quiet);
    quiet = window.setTimeout(() => { echoes = 0; told = []; }, 1000);
  }, { immediate: true });
  if (invitation) act({ do: 'join.open', value: invitation });
}
export function coreOpens(id: ScreenId) {
  if (told.includes(id)) return void (told = told.filter(t => t !== id));
  open(id);
  if (!isTab(id) && !known.some(k => k.id === id)) known = [...known, { id, sheet: sheets.value.includes(id) }];
}
export function coreCloses() {
  if (echoes) return void echoes--; // its answer to a sheet we closed
  known = known.slice(0, pages.value.length);
  close(sheets.value.length);
}
export function coreGoesBack() {
  known = known.slice(0, -1);
  close();
}
