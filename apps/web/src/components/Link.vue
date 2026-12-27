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
.link.field > .name { flex: 1 0 auto; max-width: none; }
.link.field > .name:has(+ .aside) { max-width: 70%; }
.link .aside { flex: 0 1 auto; display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
.link .icon, .link .aside { color: var(--text-muted); }
@media (hover: hover) { .link:hover { background: color-mix(in srgb, var(--text) 4%, transparent); } }
</style>
