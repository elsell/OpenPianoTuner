<script setup lang="ts">
import { defaults, type RowNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Node from './Node.vue';

defineProps<{ node: RowNode }>();
</script>

<template>
  <div class="row" :class="[node.align ?? defaults.row.align, { wrap: read(node.wrap ?? defaults.row.wrap) }]" :style="{ '--gap': `var(--space-${node.gap ?? defaults.row.gap})` }">
    <Node v-for="n in node.children" :key="n.id" :node="n" />
  </div>
</template>

<style>
.row { display: flex; gap: var(--gap); align-items: center; min-width: 0; }
.row.top { align-items: flex-start; }
.row.baseline { align-items: baseline; }
.row.wrap { flex-wrap: wrap; }
.row > * { min-width: 0; }
.row > .grow { flex: var(--grow) 1 0px; }
.row.grow { align-items: stretch; }
.row > .text.type-label:not(.grow) { flex: none; }
.row > .button { flex: none; }
/* Beside other controls a menu needs no name in sight. */
.row > .menu > .name { position: absolute; opacity: 0; }
.row > .menu { flex: 0 1 auto; margin-inline-start: auto; }
.row > .button.grow { flex: var(--grow) 1 0px; }
</style>
