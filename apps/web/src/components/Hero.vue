<script setup lang="ts">
import { defaults, type HeroNode } from '../generated/contract.ts';
import { read } from '../live.ts';
import Icon from './Icon.vue';

defineProps<{ node: HeroNode }>();
</script>

<template>
  <div class="hero" :class="`tone-${read(node.tone ?? defaults.hero.tone)}`">
    <span class="seal"><Icon :name="read(node.icon)" /></span>
    <h2 class="type-title">{{ read(node.title) }}</h2>
    <p v-if="node.text" class="type-body">{{ read(node.text) }}</p>
  </div>
</template>

<style>
.hero { display: grid; justify-items: center; gap: var(--space-xs); padding: var(--space-l) var(--space-l) var(--space-s); text-align: center; text-wrap: balance; }
.seal { display: grid; place-items: center; width: calc(1.5 * var(--touch)); height: calc(1.5 * var(--touch)); margin-bottom: var(--space-s); border-radius: 50%; background: color-mix(in srgb, var(--tone) 14%, var(--surface)); color: var(--tone); }
.seal .icon { width: calc(.75 * var(--touch)); height: calc(.75 * var(--touch)); }
.hero p { max-width: 30em; color: var(--text-secondary); }
</style>
