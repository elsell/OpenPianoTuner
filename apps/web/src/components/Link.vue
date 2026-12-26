<script setup lang="ts">
import type { LinkNode } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import Icon from './Icon.vue';

defineProps<{ node: LinkNode }>();
</script>

<template>
  <button type="button" class="link field" @click="act({ do: 'app.open', screen: node.opens })">
    <Icon v-if="node.icon" :name="read(node.icon)" />
    <span class="name">{{ read(node.title) }}</span>
    <span v-if="node.detail" class="aside">{{ read(node.detail) }}</span>
    <Icon name="next" />
  </button>
</template>

<style>
.link { width: 100%; text-align: start; outline-offset: -3px; }
.link.field > .name { flex: 1; max-width: none; }
.link .icon, .link .aside { color: var(--text-muted); }
@media (hover: hover) { .link:hover { background: color-mix(in srgb, var(--text) 4%, transparent); } }
</style>
