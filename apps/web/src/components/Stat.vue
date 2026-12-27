<script setup lang="ts">
import { defaults, type StatNode } from '../generated/contract.ts';
import { read } from '../live.ts';

defineProps<{ node: StatNode }>();
</script>

<template>
  <dl class="stat" :class="[`tone-${read(node.tone ?? defaults.stat.tone)}`, { large: node.large }]">
    <dt class="type-label">{{ read(node.label) }}</dt>
    <dd class="value" :class="{ nothing: !read(node.value) }">{{ read(node.value) || "–" }}</dd>
    <dd v-if="node.detail && read(node.detail)" class="type-detail">{{ read(node.detail) }}</dd>
  </dl>
</template>

<style>
.stat { min-width: 0; }
.stat dt { color: var(--text-muted); }
.stat .value:not(.nothing) { color: var(--tone); }
.stat .value { font: var(--type-title); font-variant-numeric: tabular-nums; }
.stat dd:not(.value) { color: var(--text-secondary); }
/* What a screen is about. */
.stat.large { text-align: center; }
.stat.large .value { color: var(--text); font: var(--type-amount); font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
.stat.large dd:not(.value) { color: var(--tone); }
/* Side by side a value stays on its line, or everything under the row would move when the words change. Only when there really is
   no room for all of them does the last go below. */
.row:has(> .stat) { flex-wrap: wrap; }
.row > .stat { min-width: min-content; }
.row > .stat .value { white-space: nowrap; }
@media (max-width: 1099px) { .row > .stat .value { font: var(--type-value); font-variant-numeric: tabular-nums; } }
.panel > .stat + .stat { padding-top: var(--space-m); border-top: 1px solid var(--line); }
[data-tight] .panel > .stat + .stat { padding-top: var(--space-s); }
/* No height to spare: the value goes beside its label. */
[data-tight='2'] .panel > .stat { display: grid; grid-template-columns: 1fr auto; align-items: center; column-gap: var(--space-m); }
[data-tight='2'] .panel > .stat .value { grid-area: 1 / 2 / span 2; }
/* A column of nothing but values shares its height between them, and they can be read from the piano. */
@media (min-width: 700px) and (min-height: 700px) {
  .part > .panel:not(:has(> :not(.stat))) > .stat { display: flex; flex: 1 1 auto; flex-direction: column; justify-content: center; }
  .part > .panel:not(:has(> :not(.stat))) .value { font-size: 2.25em; line-height: 1.2; }
}
</style>
