<script setup lang="ts">
import { defaults, type StatNode } from '../generated/contract.ts';
import { read } from '../live.ts';

defineProps<{ node: StatNode }>();
</script>

<template>
  <dl class="stat" :class="`tone-${read(node.tone ?? defaults.stat.tone)}`">
    <dt class="type-label">{{ read(node.label) }}</dt>
    <dd class="value type-value" :class="{ nothing: !read(node.value) }">{{ read(node.value) || "–" }}</dd>
    <dd v-if="node.detail" class="type-detail">{{ read(node.detail) }}</dd>
  </dl>
</template>

<style>
.stat { min-width: 0; }
.stat dt { color: var(--text-muted); }
.stat .value:not(.nothing) { color: var(--tone); }
.stat .value { overflow-wrap: anywhere; }
.stat dd:not(.value) { color: var(--text-secondary); }
/* On its own in a panel a value is what the panel is about. */
.panel > .stat .value:not(.nothing) { color: var(--tone); }
.stat .value { font: var(--type-title); font-variant-numeric: tabular-nums; }
.panel > .stat + .stat { padding-top: var(--space-m); border-top: 1px solid var(--line); }
[data-tight] .panel > .stat + .stat { padding-top: var(--space-s); }
</style>
