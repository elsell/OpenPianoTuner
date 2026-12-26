<script setup lang="ts">
import { computed } from 'vue';
import type { StatusNode, Tone } from '../generated/contract.ts';
import { read } from '../live.ts';

const props = defineProps<{ node: StatusNode }>();
const done = computed(() => Math.min(1, Math.max(0, read<number>(props.node.progress))));
</script>

<template>
  <div class="status" :class="[`tone-${read<Tone>(node.tone)}`, { strong: read<boolean>(node.strong) }]">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <circle class="track" cx="10" cy="10" r="8" />
      <circle class="done" cx="10" cy="10" r="8" pathLength="1" :stroke-dasharray="`${done} 1`" :class="{ none: !done }" />
    </svg>
    <p role="status" class="word type-headline">{{ read<string>(node.word) }}</p>
    <p class="why type-label">{{ read<string>(node.detail) }}</p>
  </div>
</template>

<style>
.status { display: grid; grid-template-columns: auto auto 1fr; align-items: center; column-gap: var(--space-s); color: var(--text-secondary); }
.status svg { width: var(--space-xl); height: var(--space-xl); fill: none; stroke-width: 2.5; transform: rotate(-90deg); }
.status .track { stroke: var(--line); }
.status .done { stroke: var(--tone); }
.status .done.none { stroke: none; }
.status .word { white-space: nowrap; }
.status.strong .word { color: var(--tone); }
/* Always room for two lines, so nothing below moves when the words change. */
.status .why { min-width: 0; min-height: 2lh; align-content: center; color: var(--text-muted); text-align: end; font-variant-numeric: tabular-nums; }
</style>
