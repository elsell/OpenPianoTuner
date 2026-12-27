<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, provide, ref, watch } from 'vue';
import { useRefit } from '../fit.ts';
import type { GraphNode, GraphsNode } from '../generated/contract.ts';
import { graphsKey } from '../graphs.ts';
import { act, read } from '../live.ts';
import { said } from '../words.ts';
import Node from './Node.vue';

const props = defineProps<{ node: GraphsNode }>();
const graphs = computed(() => props.node.children.filter((n): n is GraphNode => n.type === 'graph').map(n => ({ node: n, name: n.name })));
const value = computed(() => read<string>(props.node.value));
const big = computed(() => !!read<unknown>(props.node.big));
const at = computed(() => Math.max(0, graphs.value.findIndex(g => g.name === value.value)));

/** The room there is, and how many graphs it takes: each needs about a phone's width and two fingers' worth of drawing. */
const room = ref({ width: 0, height: 0 });
const columns = computed(() => (big.value ? 1 : Math.max(1, Math.floor(room.value.width / 300))));
const rows = computed(() => (big.value ? 1 : Math.max(1, Math.floor(room.value.height / 180))));

/** The first column in view, and whether graph `i` is in view, or `near` enough to come into it with one swipe. */
const first = ref(0);
const shows = (i: number, near = 0) => { const c = Math.floor(i / rows.value); return c >= first.value - near && c < first.value + columns.value + near; };

const pages = ref<HTMLElement>();
const names = ref<HTMLElement>();
const step = () => { const p = pages.value!; return (p.clientWidth + parseFloat(getComputedStyle(p).columnGap)) / columns.value; };
/** Brings the graph in front into view, if it isn't. */
function reveal(behavior: ScrollBehavior) {
  const p = pages.value;
  if (!p?.clientWidth) return;
  const c = Math.floor(at.value / rows.value);
  const to = Math.min(c, Math.max(first.value, c - columns.value + 1));
  // where words run from right to left, the browser counts the other way
  p.scrollTo({ left: (getComputedStyle(p).direction === 'rtl' ? -1 : 1) * to * step(), behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : behavior });
  if (behavior === 'instant') first.value = to;
}
let settling = 0;
function scrolled() {
  first.value = Math.max(0, Math.round(Math.abs(pages.value!.scrollLeft) / step()));
  clearTimeout(settling);
  settling = window.setTimeout(() => {
    const front = graphs.value[first.value * rows.value];
    if (front && !shows(at.value)) act(props.node.show, { value: front.name });
  }, 140);
}
const watcher = new ResizeObserver(([e]) => { if (e) room.value = { width: e.contentRect.width, height: e.contentRect.height }; });
onMounted(() => watcher.observe(pages.value!));
onBeforeUnmount(() => { watcher.disconnect(); clearTimeout(settling); });
watch([room, columns, rows], () => reveal('instant'), { flush: 'post' });
watch(at, () => { if (!shows(at.value)) reveal('smooth'); });
/** The names slide along with the graphs. */
watch(() => graphs.value.findIndex((_, i) => shows(i)), i => {
  const row = names.value;
  const name = row?.children[columns.value * rows.value > 1 ? i : Math.max(i, 0)] as HTMLElement | undefined;
  if (row && name) row.scrollTo({ left: name.offsetLeft - (row.clientWidth - name.offsetWidth) / 2, behavior: 'smooth' });
}, { flush: 'post' });
onMounted(() => { const n = names.value?.children[at.value] as HTMLElement | undefined; if (n) names.value!.scrollLeft = n.offsetLeft - (names.value!.clientWidth - n.offsetWidth) / 2; });

provide(graphsKey, {
  big,
  zoomed: computed(() => read<string>(props.node.zoomed)),
  alone: computed(() => columns.value * rows.value === 1),
  size: name => act(props.node.size, { value: name }),
  whole: () => act(props.node.whole),
});
useRefit();
</script>

<template>
  <div class="graphs" :data-big="big || undefined">
    <div ref="names" class="graph-names" role="group" :aria-label="said('graphs')">
      <button v-for="(g, i) in graphs" :key="g.name" type="button" class="type-label" :aria-current="shows(i) || undefined" @click="act(node.show, { value: g.name })">{{ read(g.node.title) }}</button>
    </div>
    <div ref="pages" class="graph-pages" :style="{ '--columns': columns, '--rows': rows }" @scroll.passive="scrolled">
      <div v-for="(g, i) in graphs" :key="g.name" class="graph-page" :inert="!shows(i)"><Node v-if="shows(i, 1)" :node="g.node" /></div>
    </div>
  </div>
</template>

<style>
.graphs { display: flex; flex-direction: column; gap: var(--space-xs); min-width: 0; min-height: calc(4.5 * var(--touch)); }
.graph-names { position: relative; display: flex; flex: none; margin-inline: calc(-1 * var(--space-l)); padding-inline: var(--space-s); overflow-x: auto; scrollbar-width: none; mask: linear-gradient(to right, transparent, #000 var(--space-l) calc(100% - 2 * var(--space-l)), transparent); }
.graph-names:dir(rtl) { mask-image: linear-gradient(to left, transparent, #000 var(--space-l) calc(100% - 2 * var(--space-l)), transparent); }
.graph-names::-webkit-scrollbar, .graph-pages::-webkit-scrollbar { display: none; }
.graph-names button { flex: none; min-height: calc(var(--touch) - 8px); padding-inline: var(--space-s); border-radius: var(--radius-control); color: var(--text-muted); white-space: nowrap; }
.graph-names button[aria-current] { color: var(--accent); }
@media (hover: hover) { .graph-names button:hover { color: var(--text); } }
.graph-pages { --gap: var(--space-xl); display: grid; flex: 1 1 0; grid-auto-flow: column; grid-template-rows: repeat(var(--rows), minmax(0, 1fr)); grid-auto-columns: calc((100% - (var(--columns) - 1) * var(--gap)) / var(--columns)); gap: var(--space-m) var(--gap); min-height: 0; overflow: auto hidden; overscroll-behavior-x: contain; scroll-snap-type: x mandatory; scrollbar-width: none; }
.graph-page { position: relative; min-width: 0; min-height: 0; scroll-snap-align: start; scroll-snap-stop: always; }
[data-tight] .graphs { min-height: calc(3.75 * var(--touch)); }
[data-tight='2'] .graph-names button { min-height: calc(.65 * var(--touch)); }
</style>
