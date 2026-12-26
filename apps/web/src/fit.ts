// A `fixed` screen never scrolls. When its parts need more height than the window has, spacing tightens first, and then the least
// important parts step aside, pictures before words and controls, the last one first. Nothing here knows any screen by name.
import { type InjectionKey, inject, nextTick, onBeforeUnmount, onMounted, onUpdated, provide, type Ref } from 'vue';

const key: InjectionKey<() => void> = Symbol('fit');

/** Parts that carry words or controls. A panel with none of them is only a picture. */
const SOLID = '.stat, .reading, .status, .badge, .button, .banner, .choice:not(.segmented), .text:not(.type-label)';
const all = (from: Element, what: string) => [...from.querySelectorAll<HTMLElement>(what)];
/** A row that holds nothing else goes as one, so it leaves no gap. */
const whole = (e: HTMLElement, what: string) => {
  const row = e.parentElement;
  return row?.matches('.row') && [...row.children].every(c => c.matches(what)) ? row : e;
};

/** From the least to the most important. */
function parts(body: HTMLElement): HTMLElement[] {
  const panels = all(body, '.panel').reverse();
  const pictures = panels.filter(p => !p.querySelector(SOLID));
  const within = (what: string) => panels.filter(p => !pictures.includes(p)).flatMap(p => all(p, what).reverse());
  return [...new Set([
    ...pictures,
    ...within('.drawing.fill, .list').map(e => whole(e, '.drawing, .list')),
    ...within('.drawing:not(.fill)'),
    ...within('.row > .stat').map(e => whole(e, '.stat')).filter(e => e.matches('.row')),
  ])];
}

export function useFit(body: Ref<HTMLElement | undefined>, fixed: () => boolean) {
  let due = 0;
  const run = () => {
    due = 0;
    const b = body.value;
    if (!b) return;
    for (const e of all(b, '[data-aside]')) e.removeAttribute('data-aside');
    b.removeAttribute('data-tight');
    b.removeAttribute('data-over');
    if (!fixed()) return;
    const holders = [b, ...all(b, '.split, .part')];
    const fits = () => holders.every(e => e.scrollHeight <= e.clientHeight + 1);
    if (fits()) return;
    for (const much of ['1', '2']) {
      b.setAttribute('data-tight', much);
      if (fits()) return;
    }
    const aside: HTMLElement[] = [];
    for (const e of parts(b)) {
      e.setAttribute('data-aside', '');
      aside.push(e);
      if (fits()) break;
    }
    // Large text on a very small window: better to scroll than to lose a control.
    if (!fits()) b.setAttribute('data-over', '');
    // Something big made room, so what went before it may fit again.
    for (const e of aside.reverse()) {
      e.removeAttribute('data-aside');
      if (!fits()) e.setAttribute('data-aside', '');
    }
    b.setAttribute('data-tight', '1');
    if (!fits()) b.setAttribute('data-tight', '2');
  };
  const later = () => { due ||= requestAnimationFrame(run); };
  const watcher = new ResizeObserver(later);
  onMounted(() => { watcher.observe(body.value!); void nextTick(run); });
  onBeforeUnmount(() => { watcher.disconnect(); cancelAnimationFrame(due); });
  provide(key, later);
}

/** For parts whose height can change while the screen is open. */
export function useRefit() {
  const refit = inject(key, () => {});
  onMounted(refit);
  onUpdated(refit);
  onBeforeUnmount(refit);
}
