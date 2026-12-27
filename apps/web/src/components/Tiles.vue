<script setup lang="ts">
import type { TilesNode } from '../generated/contract.ts';
import Node from './Node.vue';

defineProps<{ node: TilesNode }>();
</script>

<template>
  <div class="tiles"><Node v-for="n in node.children" :key="n.id" :node="n" /></div>
</template>

<style>
/* Two side by side on a phone, up to four elsewhere. Those of a line share it. */
.tiles { display: flex; flex-wrap: wrap; gap: var(--space-m); }
.tiles > * { flex: 1 1 calc(50% - var(--space-m)); }
@media (min-width: 700px) {
  .tiles > * { flex-basis: calc(100% / 3 - var(--space-m)); }
  .tiles > :first-child:nth-last-child(4), .tiles > :first-child:nth-last-child(4) ~ * { flex-basis: calc(25% - var(--space-m)); }
}
</style>
