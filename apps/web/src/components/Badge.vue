<script setup lang="ts">
import { type BadgeNode, defaults } from '../generated/contract.ts';
import { read } from '../live.ts';

defineProps<{ node: BadgeNode }>();
</script>

<template>
  <span class="badge" :class="`tone-${read(node.tone ?? defaults.badge.tone)}`"><span class="pill type-label">{{ read(node.text) }}</span></span>
</template>

<style>
.badge { display: flex; }
.badge > .pill { white-space: normal; }
.pill { padding: var(--space-xs) var(--space-s); border-radius: var(--radius-control); background: color-mix(in srgb, var(--tone, var(--text)) 12%, transparent); color: var(--tone, var(--text)); white-space: nowrap; }
</style>
