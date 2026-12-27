// A `fixed` screen never scrolls. When its parts need more height than the window has, spacing tightens first, and then the parts
// the screen marked with `yields` step aside, the highest first. Nothing here knows any screen by name.
import { type InjectionKey, inject, nextTick, onBeforeUnmount, onMounted, onUpdated, provide, type Ref } from 'vue';

const key: InjectionKey<() => void> = Symbol('fit');

const all = (from: Element, what: string) => [...from.querySelectorAll<HTMLElement>(what)];
/** What a screen says may leave, the least important first. */
const parts = (body: HTMLElement) => all(body, '[data-yields]').sort((a, b) => Number(b.dataset.yields) - Number(a.dataset.yields));

export function useFit(body: Ref<HTMLElement | undefined>, fixed: () => boolean) {
  let due = 0;
  const run = () => {
    due = 0;
    const b = body.value;
    if (!b) return;
    const bar = b.parentElement?.querySelector(':scope > .bar');
    // In a language with long words the controls take two lines.
    bar?.removeAttribute('data-long');
    if (bar && all(bar, '.button').some(e => e.scrollWidth > e.clientWidth + 1)) bar.setAttribute('data-long', '');
    for (const e of all(b, '[data-aside]')) e.removeAttribute('data-aside');
    b.removeAttribute('data-tight');
    b.removeAttribute('data-over');
    if (!fixed()) return;
    // A graph made large has its column, which is the whole screen when the parts are one above the other.
    const big = b.querySelector('[data-big]');
    let column = big?.closest<HTMLElement>('.part') ?? b;
    if (getComputedStyle(column).display === 'contents') column = b;
    const gone = big ? parts(column).filter(e => !e.contains(big)) : [];
    for (const e of gone) e.setAttribute('data-aside', '');
    const holders = [b, ...all(b, '.split, .part')];
    const fits = () => holders.every(e => e.scrollHeight <= e.clientHeight + 1);
    if (fits()) return;
    for (const much of ['1', '2']) {
      b.setAttribute('data-tight', much);
      if (fits()) return;
    }
    const aside: HTMLElement[] = [];
    for (const e of parts(b).filter(e => !gone.includes(e))) {
      e.setAttribute('data-aside', '');
      aside.push(e);
      if (fits()) break;
    }
    // Large text on a very small window: better to scroll through everything than to lose a part.
    if (!fits()) {
      for (const e of aside) e.removeAttribute('data-aside');
      b.setAttribute('data-over', '');
      return;
    }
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
