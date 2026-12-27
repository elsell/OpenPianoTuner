<script setup lang="ts">
import { computed } from 'vue';
import type { PhotosNode, Row } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import Photo from './Photo.vue';

const props = defineProps<{ node: PhotosNode }>();
const rows = computed(() => read<Row[]>(props.node.items) ?? []);
const large = computed(() => read<boolean>(props.node.large ?? false));
</script>

<template>
  <ul v-if="rows.length" class="photos" :class="{ large }">
    <li v-for="r in rows" :key="r.id">
      <button v-if="node.action" type="button" @click="act(node.action, { id: r.id })"><Photo :id="r.id" :words="r.title" /><span class="type-label">{{ r.title }}</span></button>
      <Photo v-else :id="r.id" :words="r.title" />
    </li>
  </ul>
  <p v-else class="photos none type-detail">{{ node.empty ? read(node.empty) : '' }}</p>
</template>

<style>
.photos { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(2 * var(--touch)), 1fr)); gap: var(--space-m) var(--space-s); }
.photos button { display: grid; gap: var(--space-xs); width: 100%; text-align: start; }
.photos button > span:last-child { overflow: hidden; color: var(--text-secondary); text-overflow: ellipsis; white-space: nowrap; }
.photos.large { display: block; }
.photos.none { display: block; color: var(--text-muted); }
</style>
