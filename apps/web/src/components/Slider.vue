<script setup lang="ts">
import { computed, useId } from 'vue';
import type { SliderNode } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: SliderNode }>();
const id = useId();
const { shown, hold } = useHeld(() => read<number>(props.node.value));
const min = computed(() => read(props.node.min));
const max = computed(() => read(props.node.max));
const share = computed(() => (max.value > min.value ? (shown.value - min.value) / (max.value - min.value) : 0));

function slide(e: Event) {
  const value = (e.target as HTMLInputElement).valueAsNumber;
  hold(value, e.type === 'input');
  act(props.node.action, { value });
}
</script>

<template>
  <div class="slider">
    <label :for="id">{{ read(node.title) }}</label>
    <output :for="id" class="type-value">{{ read(node.shown) }}</output>
    <input :id="id" type="range" :min="min" :max="max" :step="read(node.step)" :value="shown" :aria-valuetext="read(node.shown)" :style="{ '--share': share }" @input="slide" @change="slide" />
  </div>
</template>

<style>
.slider { display: grid; grid-template-columns: 1fr auto; column-gap: var(--space-m); align-items: baseline; }
.slider output { color: var(--text-secondary); }
.slider input { --thumb: var(--space-xl); --at: calc(var(--thumb) / 2 + (100% - var(--thumb)) * var(--share)); grid-column: 1 / -1; appearance: none; width: 100%; height: var(--touch); margin: 0; background: linear-gradient(to right, var(--accent) var(--at), var(--line) var(--at)) center / 100% var(--space-xs) no-repeat; cursor: pointer; touch-action: pan-y; }
.slider input:dir(rtl) { background-image: linear-gradient(to left, var(--accent) var(--at), var(--line) var(--at)); }
.slider input::-webkit-slider-thumb { appearance: none; width: var(--thumb); height: var(--thumb); border: 2px solid var(--accent); border-radius: 50%; background: var(--surface); }
.slider input::-moz-range-thumb { box-sizing: border-box; width: var(--thumb); height: var(--thumb); border: 2px solid var(--accent); border-radius: 50%; background: var(--surface); }
</style>
