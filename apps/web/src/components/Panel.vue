<script setup lang="ts">
import { useId } from 'vue';
import type { PanelNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Node from './Node.vue';

defineProps<{ node: PanelNode }>();
const id = useId();
</script>

<template>
  <section class="panel" :aria-labelledby="node.title ? id : undefined">
    <header v-if="node.title || node.detail" class="panel-head">
      <h2 v-if="node.title" :id="id" class="type-label">{{ read(node.title) }}</h2>
      <p v-if="node.detail" class="type-label">{{ read(node.detail) }}</p>
    </header>
    <Node v-for="n in node.children" :key="n.id" :node="n" />
  </section>
</template>

<style>
.panel { --end: var(--space-l); display: flex; flex-direction: column; gap: var(--space-m); min-width: 0; padding: var(--space-m) var(--space-l) var(--end); border-radius: var(--radius-panel); background: var(--surface); }
.panel-head { display: flex; align-items: baseline; justify-content: space-between; gap: var(--space-m); }
.panel-head h2 { flex: none; color: var(--text); }
.panel-head h2:not(:only-child) { max-width: 70%; }
.panel-head p { min-width: 0; color: var(--text-muted); text-align: end; font-variant-numeric: tabular-nums; }
.panel > .grow { flex: var(--grow) 1 0px; }
.panel > .button:not(.fill) { align-self: flex-start; }
/* A list that scrolls runs on to the edge of the panel, not to a line above it. */
.panel > :is(.list, .choice.list):last-child { margin-bottom: calc(-1 * var(--end)); padding-bottom: var(--end); }
[data-tight] .panel { --end: var(--space-m); gap: var(--space-s); padding: var(--space-s) var(--space-m) var(--end); }
</style>
