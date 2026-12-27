<script setup lang="ts">
import { computed, inject, provide, useId } from 'vue';
import type { GraphNode } from '../generated/contract.ts';
import { graphsKey, zoomedKey } from '../graphs.ts';
import { read } from '../live.ts';
import { said } from '../words.ts';
import Icon from './Icon.vue';
import Node from './Node.vue';

const props = defineProps<{ node: GraphNode }>();
const id = useId();
const all = inject(graphsKey)!;
const name = computed(() => props.node.name);
const size = computed(() => said(all.big.value ? 'smaller' : 'larger', { graph: read(props.node.title) }));
const zoomed = computed(() => all.zoomed.value === name.value);
provide(zoomedKey, zoomed);
/** A drawing and a button take their own taps. One anywhere else makes the graph larger or smaller. */
const tap = (e: MouseEvent) => { if (!(e.target as Element).closest('button, .drawing')) all.size(name.value); };
</script>

<template>
  <section class="graph" :aria-labelledby="id" @click="tap">
    <header class="graph-head type-label">
      <h3 :id="id" :class="{ unseen: all.alone.value }">{{ read(node.title) }}</h3>
      <p v-if="node.detail">{{ read(node.detail) }}</p>
      <button v-if="zoomed" type="button" class="graph-button" :title="said('whole')" :aria-label="said('whole')" @click="all.whole"><Icon name="whole" /></button>
      <button type="button" class="graph-button" :title="said(all.big.value ? 'smaller-short' : 'larger-short')" :aria-label="size" @click="all.size(name)"><Icon :name="all.big.value ? 'smaller' : 'larger'" /></button>
    </header>
    <Node v-for="n in node.children" :key="n.id" :node="n" />
  </section>
</template>

<style>
.graph { touch-action: pan-x pan-y; display: flex; flex-direction: column; min-width: 0; min-height: 0; height: 100%; }
.graph-head { display: flex; align-items: center; gap: var(--space-s); color: var(--text-muted); }
.graph-head h3 { flex: none; font: inherit; color: var(--text); }
.graph-head p { flex: 1; min-width: 0; font-variant-numeric: tabular-nums; }
.graph-button { position: relative; display: grid; flex: none; place-items: center; width: calc(.75 * var(--touch)); height: calc(.75 * var(--touch)); border-radius: var(--radius-control); color: var(--text-secondary); }
.graph-button:first-of-type { margin-inline-start: auto; }
/* Drawn smaller than a finger, but not harder to hit. */
.graph-button::after { content: ''; position: absolute; inset: calc(-.125 * var(--touch)) 0; }
@media (hover: hover) { .graph-button:hover { background: var(--surface-sunken); } }
.graph > .grow { flex: var(--grow) 1 0px; min-height: 0; }
.graph > .list { overflow-y: auto; margin-inline: calc(-1 * var(--space-s)); scrollbar-width: thin; }
.graph > .list .item { padding-inline: var(--space-s); }
.graph > .list .item::before { inset-inline: var(--space-s) !important; }
.graph > .list.none { padding: var(--space-s); }
</style>
