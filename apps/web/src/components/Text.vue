<script setup lang="ts">
import { computed } from 'vue';
import { useRefit } from '../fit.ts';
import { defaults, type TextNode } from '../generated/contract.ts';
import { read } from '../live.ts';

const props = defineProps<{ node: TextNode }>();
const style = computed(() => props.node.style ?? defaults.text.style);
useRefit();
</script>

<template>
  <component :is="style === 'title' ? 'h2' : 'p'" class="text" :class="[`type-${style}`, `tone-${read(node.tone ?? defaults.text.tone)}`, node.align ?? defaults.text.align]">{{ read(node.text) }}</component>
</template>

<style>
.text { color: var(--tone); text-wrap: pretty; }
/* A live sentence keeps two lines, so the drawings beside it hold still. */
.fixed .text.type-detail { min-height: 2lh; }
@media (min-width: 1400px) { .fixed .text.type-detail { min-height: 1lh; } }
.text.center { text-align: center; text-wrap: balance; }
</style>
