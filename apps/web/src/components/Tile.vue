<script setup lang="ts">
import { defaults, type TileNode } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import Icon from './Icon.vue';

defineProps<{ node: TileNode }>();
</script>

<template>
  <button type="button" class="tile" :class="{ leads: read(node.leads ?? defaults.tile.leads) }" @click="act(node.action)">
    <Icon :name="read(node.icon)" />
    <span class="type-headline">{{ read(node.title) }}</span>
    <span v-if="node.detail" class="type-detail">{{ read(node.detail) }}</span>
  </button>
</template>

<style>
.tile { display: grid; grid-template-rows: auto auto 1fr; justify-items: start; gap: 2px; min-width: 0; min-height: calc(2 * var(--touch)); padding: var(--space-l); border-radius: var(--radius-panel); background: var(--surface); text-align: start; }
.tile .icon { width: 1.5em; height: 1.5em; margin-bottom: var(--space-s); color: var(--accent); }
.tile > span { min-width: 0; overflow-wrap: anywhere; text-wrap: pretty; }
.tile .type-detail { color: var(--text-secondary); }
.tile.leads { background: var(--accent); color: var(--on-accent); }
.tile.leads :is(.icon, .type-detail) { color: inherit; }
@media (hover: hover) { .tile:hover { box-shadow: inset 0 0 0 100vmax color-mix(in srgb, var(--text) 5%, transparent); } }
.tile:active { box-shadow: inset 0 0 0 100vmax color-mix(in srgb, var(--text) 10%, transparent); }
</style>
