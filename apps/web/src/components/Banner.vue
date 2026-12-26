<script setup lang="ts">
import { computed } from 'vue';
import { useRefit } from '../fit.ts';
import { type BannerNode, defaults } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import Icon from './Icon.vue';

const props = defineProps<{ node: BannerNode }>();
const tone = computed(() => read(props.node.tone ?? defaults.banner.tone));
useRefit();
</script>

<template>
  <div class="banner" :class="`tone-${tone}`" role="status">
    <Icon :name="tone === 'near' || tone === 'off' ? 'warning' : 'info'" />
    <p class="type-detail">{{ read(node.text) }}</p>
    <button v-if="node.button" type="button" class="type-headline" @click="act(node.action)">{{ read(node.button) }}</button>
  </div>
</template>

<style>
.banner { display: flex; align-items: center; gap: var(--space-m); padding: var(--space-s) var(--space-l); border-radius: var(--radius-panel); background: color-mix(in srgb, var(--tone) 10%, var(--surface)); }
.banner .icon { color: var(--tone); }
.banner p { flex: 1; min-width: 0; text-wrap: pretty; }
.banner button { flex: none; min-height: var(--touch); margin-block: calc(-1 * var(--space-xs)); margin-inline-end: calc(-1 * var(--space-s)); padding: 0 var(--space-s); border-radius: var(--radius-control); color: var(--tone); }
@media (hover: hover) { .banner button:hover { background: color-mix(in srgb, var(--tone) 12%, transparent); } }
[data-tight] .banner { padding-block: var(--space-xs); }
[data-tight] .banner p { font: var(--type-label); }
</style>
