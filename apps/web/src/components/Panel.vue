<script setup lang="ts">
import { useId } from 'vue';
import { defaults, type PanelNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Node from './Node.vue';

defineProps<{ node: PanelNode }>();
const id = useId();
</script>

<template>
  <section class="panel" :class="{ flush: !read(node.padded ?? defaults.panel.padded) }" :aria-labelledby="node.title ? id : undefined">
    <header v-if="node.title || node.detail" class="panel-head">
      <h2 v-if="node.title" :id="id" class="type-label">{{ read(node.title) }}</h2>
      <p v-if="node.detail" class="type-label">{{ read(node.detail) }}</p>
    </header>
    <Node v-for="n in node.children" :key="n.id" :node="n" />
  </section>
</template>

<style>
.panel { display: flex; flex-direction: column; gap: var(--space-m); min-width: 0; padding: var(--space-m) var(--space-l) var(--space-l); border-radius: var(--radius-panel); background: var(--surface); }
.panel-head { display: flex; align-items: baseline; justify-content: space-between; gap: var(--space-m); }
.panel-head h2 { flex: none; max-width: 70%; color: var(--text); }
.panel-head p { min-width: 0; color: var(--text-muted); text-align: end; font-variant-numeric: tabular-nums; }
.panel > .grow { flex: var(--grow) 1 0px; }
.panel > .button:not(.fill) { align-self: flex-start; }
/* Drawings reach almost to the edge; words keep their margin. */
.panel.flush { padding-inline: 0; }
.panel.flush > * { margin-inline: var(--space-l); }
.panel.flush > .drawing { margin-inline: var(--space-m); }
[data-tight] .panel { gap: var(--space-s); padding: var(--space-s) var(--space-m) var(--space-m); }
[data-tight] .panel.flush { padding-inline: 0; }
[data-tight] .panel.flush > * { margin-inline: var(--space-m); }
</style>
