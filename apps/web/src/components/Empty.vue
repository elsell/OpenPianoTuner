<script setup lang="ts">
import type { EmptyNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Icon from './Icon.vue';

defineProps<{ node: EmptyNode }>();
</script>

<template>
  <div class="empty">
    <Icon :name="read(node.icon)" />
    <h2 class="type-title">{{ read(node.title) }}</h2>
    <p v-if="node.text" class="type-body">{{ read(node.text) }}</p>
  </div>
</template>

<style>
.empty { display: grid; align-content: center; justify-items: center; gap: var(--space-s); padding: var(--space-xl) var(--space-l); text-align: center; text-wrap: balance; }
.empty .icon { width: var(--touch); height: var(--touch); margin-bottom: var(--space-s); color: var(--text-muted); stroke-width: 1.25; }
.empty p { max-width: 26em; color: var(--text-secondary); }
</style>
