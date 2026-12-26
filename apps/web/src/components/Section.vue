<script setup lang="ts">
import { useId } from 'vue';
import type { SectionNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Node from './Node.vue';

defineProps<{ node: SectionNode }>();
const id = useId();
</script>

<template>
  <section class="section" :aria-labelledby="node.title ? id : undefined">
    <h2 v-if="node.title" :id="id" class="type-label">{{ read(node.title) }}</h2>
    <div class="group"><Node v-for="n in node.children" :key="n.id" :node="n" /></div>
    <p v-if="node.footer" class="footer type-detail">{{ read(node.footer) }}</p>
  </section>
</template>

<style>
.section > h2 { margin: 0 var(--space-l) var(--space-s); color: var(--text-secondary); }
.section > .footer { margin: var(--space-s) var(--space-l) 0; color: var(--text-muted); text-wrap: pretty; }
.group { display: flow-root; overflow: clip; border-radius: var(--radius-panel); background: var(--surface); }
.group > * { position: relative; }
.group > :where(:not(.list, .choice.list)) { padding: var(--space-m) var(--space-l); }
/* A hairline between rows, starting where the words start. */
.group > * + *::before, .group .item + .item::before { content: ''; position: absolute; top: 0; left: var(--space-l); right: 0; border-top: 1px solid var(--line); pointer-events: none; }
/* Buttons that aren't the main thing to do are rows of the group. */
.group > .button { justify-content: flex-start; width: 100%; min-height: calc(var(--touch) + var(--space-s)); border-radius: 0; background: none; color: var(--accent); font: var(--type-body); outline-offset: -3px; }
.group > .button.destructive { color: var(--off); }
.group > .button.primary { justify-content: center; margin: var(--space-m) var(--space-l); width: calc(100% - 2 * var(--space-l)); min-height: var(--touch); border-radius: var(--radius-control); background: var(--accent); color: var(--on-accent); font: var(--type-headline); outline-offset: 2px; }
.group > .button.primary::before { display: none; }
.group > .button:disabled { color: var(--text-muted); }
.group > .button.primary:disabled { background: var(--surface-sunken); }
.group > .banner { border-radius: 0; }
.group > .drawing { margin: var(--space-m) var(--space-l); padding: 0; }
</style>
