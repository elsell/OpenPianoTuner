// Which canvas shows which of the core's pictures. The core keeps one size for each picture, so when a sheet shows one that the
// tab under it shows as well, the sheet has it until it closes.
import { watch } from 'vue';
import type { DrawingName } from './generated/contract.ts';
import { live, toCore } from './live.ts';
import type { Picture } from './messages.ts';
import { forgetInk, paint } from './paint.ts';

export type Place = { name: DrawingName; canvas: HTMLCanvasElement; width: number; height: number; last?: Picture };

const places = new Map<DrawingName, Place[]>();
const top = (name: DrawingName) => places.get(name)?.at(-1);
const send = (name: DrawingName) => {
  const p = top(name);
  toCore({ do: 'place', drawing: name, width: p?.width ?? 0, height: p?.height ?? 0 });
};

export function add(place: Place) {
  places.set(place.name, [...(places.get(place.name) ?? []), place]);
}
export function remove(place: Place) {
  places.set(place.name, (places.get(place.name) ?? []).filter(p => p !== place));
  send(place.name);
}

/** The canvas has a new size: in points for the core, in the screen's own dots for sharpness. */
export function resize(place: Place, width: number, height: number, dotsWide: number, dotsHigh: number) {
  if (place.canvas.width !== dotsWide || place.canvas.height !== dotsHigh) {
    place.canvas.width = dotsWide;
    place.canvas.height = dotsHigh;
    if (place.last) paint(place.canvas, place.last, width, height);
  }
  if (place.width === width && place.height === height) return;
  Object.assign(place, { width, height });
  if (top(place.name) === place) send(place.name);
}

export function show(picture: Picture) {
  const p = top(picture.drawing);
  if (!p?.width) return;
  p.last = picture;
  paint(p.canvas, picture, p.width, p.height);
}

function repaint() {
  forgetInk();
  for (const p of places.values()) for (const one of p) if (one.last && one.width) paint(one.canvas, one.last, one.width, one.height);
}

/** Follows the theme the person picked, or the device's. */
export function followTheme() {
  const root = document.documentElement;
  const bar = document.querySelector<HTMLMetaElement>('meta[name=theme-color]');
  const apply = () => {
    if (live['settings.theme'] === 'light' || live['settings.theme'] === 'dark') root.dataset.theme = live['settings.theme'];
    else delete root.dataset.theme;
    if (bar) bar.content = getComputedStyle(root).getPropertyValue('--background').trim();
    repaint();
  };
  watch(() => live['settings.theme'], apply, { immediate: true, flush: 'sync' });
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', apply);
}
