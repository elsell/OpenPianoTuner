<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';
import { imageOf, imagesKept } from '../images.ts';
import { said } from '../words.ts';
import Icon from './Icon.vue';

const props = defineProps<{ id: string; words: string }>();
const address = ref<string>();
const missing = ref(false);
let asked = 0;

function forget() {
  if (address.value) URL.revokeObjectURL(address.value);
  address.value = undefined;
}
watch([() => props.id, imagesKept], async ([id], [before] = ['', 0]) => {
  if (id !== before) forget();
  if (address.value) return;
  const mine = ++asked;
  const image = await imageOf(id);
  if (mine !== asked) return;
  missing.value = !image;
  if (image) address.value = URL.createObjectURL(image);
}, { immediate: true });
onBeforeUnmount(() => { asked++; forget(); });
</script>

<template>
  <img v-if="address" class="photo" :src="address" :alt="words">
  <span v-else class="photo" role="img" :aria-label="words"><template v-if="missing"><Icon name="photo" /><span class="type-label">{{ said('photo-elsewhere') }}</span></template></span>
</template>

<style>
.photo { display: grid; place-content: center; justify-items: center; gap: var(--space-xs); width: 100%; aspect-ratio: 1; border-radius: var(--radius-control); background: var(--surface-sunken); color: var(--text-muted); object-fit: cover; text-align: center; }
.large .photo { aspect-ratio: auto; min-height: calc(4 * var(--touch)); max-height: 60dvh; object-fit: contain; }
</style>
