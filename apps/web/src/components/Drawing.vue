<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { add, type Place, remove, resize } from '../drawings.ts';
import { defaults, type DrawingNode } from '../generated/contract.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: DrawingNode }>();
const canvas = ref<HTMLCanvasElement>();
/** Where the arrow keys have moved to, 0 to 1, while the drawing has the keyboard. */
const at = ref<number>();
let place: Place;

const watcher = new ResizeObserver(([entry]) => {
  if (!entry) return;
  const { width, height } = entry.contentRect;
  const dots = entry.devicePixelContentBoxSize?.[0];
  resize(place, width, height, dots?.inlineSize ?? Math.round(width * devicePixelRatio), dots?.blockSize ?? Math.round(height * devicePixelRatio));
});
onMounted(() => {
  place = { name: props.node.name, canvas: canvas.value!, width: 0, height: 0 };
  add(place);
  try {
    watcher.observe(canvas.value!, { box: 'device-pixel-content-box' });
  } catch {
    watcher.observe(canvas.value!); // Safari
  }
});
onBeforeUnmount(() => { watcher.disconnect(); remove(place); });

const whole = (v: number) => Math.min(1, Math.max(0, v));
function tap(e: MouseEvent) {
  const box = canvas.value!.getBoundingClientRect();
  act(props.node.action, { x: whole((e.clientX - box.left) / box.width), y: whole((e.clientY - box.top) / box.height) });
}
function press(e: KeyboardEvent) {
  const step = { ArrowLeft: -0.01, ArrowRight: 0.01 }[e.key];
  if (step) at.value = whole((at.value ?? 0.5) + step);
  else if ((e.key === 'Enter' || e.key === ' ') && at.value !== undefined) act(props.node.action, { x: at.value, y: 0.75 });
  else return;
  e.preventDefault();
  e.stopPropagation();
}
</script>

<template>
  <div v-if="node.action" class="drawing taps" :class="node.height ?? defaults.drawing.height" role="button" tabindex="0" :aria-label="read(node.label)" aria-keyshortcuts="ArrowLeft ArrowRight Enter" @click="tap" @keydown="press" @blur="at = undefined">
    <canvas ref="canvas" />
    <span v-if="at !== undefined" class="cursor" :style="{ left: `${at * 100}%` }" />
  </div>
  <div v-else class="drawing" :class="node.height ?? defaults.drawing.height" role="img" :aria-label="read(node.label)"><canvas ref="canvas" /></div>
</template>

<style>
.drawing { position: relative; min-width: 0; }
.drawing canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
.drawing.taps { cursor: pointer; border-radius: var(--space-xs); touch-action: manipulation; }
.drawing.strip { height: var(--touch); }
.drawing.short { height: calc(2 * var(--touch)); }
.drawing.medium { height: calc(5 * var(--touch)); }
.drawing.fill { min-height: calc(2 * var(--touch)); }
.cursor { position: absolute; inset-block: 0; border-left: 2px solid var(--accent); translate: -1px; pointer-events: none; }
@media (min-width: 700px) and (min-height: 700px) { .drawing.strip { height: calc(1.25 * var(--touch)); } .drawing.short { height: calc(3 * var(--touch)); } }
@media (min-width: 1100px) and (min-height: 860px) { .drawing.strip { height: calc(2 * var(--touch)); } }
[data-tight='2'] .drawing.strip { height: calc(.75 * var(--touch)); }
[data-tight='2'] .drawing.short { height: calc(1.5 * var(--touch)); }
[data-tight] .drawing.fill { min-height: calc(1.25 * var(--touch)); }
</style>
