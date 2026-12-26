<script setup lang="ts">
import { defaults, type SplitNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Node from './Node.vue';

const props = defineProps<{ node: SplitNode }>();
const share = () => read(props.node.share ?? defaults.split.share);
</script>

<template>
  <div class="split" :style="{ '--first': share(), '--second': 1 - share() }">
    <div class="part"><Node v-for="n in node.first" :key="n.id" :node="n" /></div>
    <div class="part"><Node v-for="n in node.second" :key="n.id" :node="n" /></div>
  </div>
</template>

<style>
/* One above the other, all the parts share the same height, so `grow` counts across both. */
.split { display: flex; flex-direction: column; gap: var(--space-m); }
.part { display: contents; }
/* When its own drawing has stepped aside, a panel leaves the spare height to the others. */
.split > .part > .panel.grow:has(> .grow[data-aside]):not(:has(> .grow:not([data-aside]))) { flex: none; }
[data-tight] .split, [data-tight] .part { gap: var(--space-s); }
@media (min-width: 700px), (orientation: landscape) and (max-height: 499px) {
  .split { flex-direction: row; }
  .part { display: flex; flex: var(--first) 1 0px; flex-direction: column; gap: var(--space-m); min-width: 0; min-height: 0; }
  .part:last-child { flex-grow: var(--second); }
  .split > .part > .panel.grow:has(> .grow[data-aside]):not(:has(> .grow:not([data-aside]))) { flex: var(--grow) 1 0px; }
  /* Where nothing asks for the spare height the last panel has it, so both sides end on one line. */
  .part:not(:has(> .grow:not([data-aside]))) > :nth-last-child(1 of .panel:not([data-aside])) { flex: 1 0 auto; }
  .fixed .part > .panel:has(> .choice.list) { flex-grow: 1; }
}
</style>
