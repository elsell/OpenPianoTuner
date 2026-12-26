<script setup lang="ts">
import icons from 'virtual:icons';

defineProps<{ name: keyof typeof icons }>();
</script>

<template>
  <svg class="icon" :class="{ solid: name === 'play' || name === 'stop' }" viewBox="0 0 24 24" aria-hidden="true" v-html="icons[name]" />
</template>

<style>
.icon { flex: none; width: 1.25em; height: 1.25em; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.icon.solid { fill: currentColor; }
</style>
