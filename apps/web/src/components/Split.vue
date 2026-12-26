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
[data-tight] .split, [data-tight] .part { gap: var(--space-s); }
@media (min-width: 700px), (orientation: landscape) and (max-height: 499px) {
  .split { display: grid; grid-template-columns: minmax(0, calc(var(--first) * 1fr)) minmax(0, calc(var(--second) * 1fr)); }
  .split { grid-template-rows: minmax(0, 1fr); }
  .part { display: flex; flex-direction: column; gap: var(--space-m); min-width: 0; min-height: 0; }
}
</style>
