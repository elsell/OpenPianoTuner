<script setup lang="ts">
import { inject, onBeforeUnmount, onMounted, ref } from 'vue';
import { add, type Place, remove, resize } from '../drawings.ts';
import { defaults, type DrawingNode } from '../generated/contract.ts';
import { zoomedKey } from '../graphs.ts';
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
/** Where on the drawing, 0 to 1 each way. */
const spot = (x: number, y: number) => { const b = canvas.value!.getBoundingClientRect(); return { x: whole((x - b.left) / b.width), y: whole((y - b.top) / b.height), width: b.width, height: b.height }; };

// Closer with two fingers or the wheel, and while it is close one finger or the mouse moves it.
const zoomed = inject(zoomedKey, undefined);
const down = new Map<number, { x: number; y: number }>();
/** This touch has moved the picture, so it ends without being a tap. */
let moved = false;
function zoom(by: number, x: number, y: number, dx = 0, dy = 0) {
  const s = spot(x, y);
  act(props.node.zoom, { by, x: s.x, y: s.y, dx: dx / s.width, dy: dy / s.height });
}
const middle = () => { const p = [...down.values()]; return { x: p.reduce((a, b) => a + b.x, 0) / p.length, y: p.reduce((a, b) => a + b.y, 0) / p.length, apart: p.length > 1 ? Math.hypot(p[0]!.x - p[1]!.x, p[0]!.y - p[1]!.y) : 0 }; };
let start = { x: 0, y: 0 };
/** The finger or mouse that slides along a drawing with small things to pick. It picks as soon as it lands. */
let slider: number | undefined;
function hold(e: PointerEvent) {
  if (props.node.slide && !e.button && slider === undefined) {
    slider = e.pointerId;
    moved = true; // what follows is no tap
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const { x, y } = spot(e.clientX, e.clientY);
    return act(props.node.action, { x, y });
  }
  if (!props.node.zoom || e.button || down.size > 1) return;
  if (!down.size) { moved = false; start = { x: e.clientX, y: e.clientY }; }
  down.set(e.pointerId, { x: e.clientX, y: e.clientY });
  if (down.size > 1) moved = true;
}
function drag(e: PointerEvent) {
  if (e.pointerId === slider) return act(props.node.slide, { x: spot(e.clientX, e.clientY).x });
  if (!down.has(e.pointerId)) return;
  const before = middle();
  if (down.size === 1 && !moved) {
    if (!zoomed?.value || Math.hypot(e.clientX - start.x, e.clientY - start.y) < 6) return;
    moved = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  down.set(e.pointerId, { x: e.clientX, y: e.clientY });
  const now = middle();
  zoom(before.apart > 8 && now.apart > 8 ? now.apart / before.apart : 1, now.x, now.y, now.x - before.x, now.y - before.y);
}
function lift(e: PointerEvent) {
  down.delete(e.pointerId);
  if (e.pointerId === slider) slider = undefined;
}
/** Without this the browser takes the fingers for itself and turns the page. */
const mine = (e: TouchEvent) => { if (props.node.zoom && e.cancelable && (e.touches.length > 1 || zoomed?.value)) e.preventDefault(); };
function wheel(e: WheelEvent) {
  if (!props.node.zoom || (!e.ctrlKey && canvas.value!.closest('[data-over]'))) return;
  const across = Math.abs(e.deltaX) > Math.abs(e.deltaY);
  if (!zoomed?.value && (across || e.deltaY > 0)) { if (e.ctrlKey) e.preventDefault(); return; }
  e.preventDefault();
  if (across) zoom(1, e.clientX, e.clientY, -e.deltaX);
  else zoom(Math.exp(-Math.max(-60, Math.min(60, e.deltaMode ? e.deltaY * 30 : e.deltaY)) * (e.ctrlKey ? 0.012 : 0.004)), e.clientX, e.clientY);
}
/** Safari tells of a pinch on a trackpad in its own way. */
let scale = 1;
function pinch(e: Event) {
  const g = e as Event & { scale: number; clientX: number; clientY: number };
  if (!props.node.zoom || down.size) return;
  e.preventDefault();
  if (e.type === 'gesturechange') zoom(g.scale / scale, g.clientX, g.clientY);
  scale = e.type === 'gesturechange' ? g.scale : 1;
}

function tap(e: MouseEvent) {
  // a click without a finger or a mouse comes from a screen reader
  if (moved && e.detail) return void (moved = false);
  const { x, y } = spot(e.clientX, e.clientY);
  act(props.node.action, { x, y });
}
function press(e: KeyboardEvent) {
  const step = { ArrowLeft: -0.01, ArrowRight: 0.01 }[e.key];
  const by = { '+': 1.5, '=': 1.5, '-': 1 / 1.5 }[e.key];
  if (props.node.zoom && by) act(props.node.zoom, { by, x: 0.5, y: 0.5, dx: 0, dy: 0 });
  else if (step) at.value = whole((at.value ?? 0.5) + step);
  else if ((e.key === 'Enter' || e.key === ' ') && at.value !== undefined) act(props.node.action, { x: at.value, y: 0.75 });
  else return;
  e.preventDefault();
  e.stopPropagation();
}
</script>

<template>
  <div v-if="node.action" class="drawing taps" :class="[node.height ?? defaults.drawing.height, { close: zoomed, slides: node.slide }]" role="button" tabindex="0" :aria-label="read(node.label)" aria-keyshortcuts="ArrowLeft ArrowRight Enter" @click="tap" @pointerdown="hold" @pointermove="drag" @pointerup="lift" @pointercancel="lift" @lostpointercapture="lift" @touchmove="mine" @wheel="wheel" @gesturestart="pinch" @gesturechange="pinch" @keydown="press" @blur="at = undefined">
    <canvas ref="canvas" />
    <span v-if="at !== undefined" class="cursor" :style="{ left: `${at * 100}%` }" />
  </div>
  <div v-else class="drawing" :class="node.height ?? defaults.drawing.height" role="img" :aria-label="read(node.label)"><canvas ref="canvas" /></div>
</template>

<style>
.drawing { position: relative; min-width: 0; }
.drawing canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
.drawing.taps { cursor: pointer; border-radius: var(--space-xs); touch-action: pan-x pan-y; }
.drawing.slides { touch-action: none; }
.drawing.close { cursor: grab; touch-action: none; }
.drawing.strip { height: var(--touch); }
.drawing.short { height: calc(2 * var(--touch)); }
.drawing.medium { height: calc(5 * var(--touch)); }
.drawing.tall { height: calc(6.5 * var(--touch)); }
.drawing.fill { min-height: calc(2 * var(--touch)); }
.cursor { position: absolute; inset-block: 0; border-left: 2px solid var(--accent); translate: -1px; pointer-events: none; }
@media (min-width: 700px) and (min-height: 700px) { .drawing.strip { height: calc(1.25 * var(--touch)); } .drawing.short { height: calc(3 * var(--touch)); } }
@media (min-width: 1100px) and (min-height: 860px) { .drawing.strip { height: calc(2 * var(--touch)); } }
@media (max-height: 499px) { .drawing.medium { height: calc(2.5 * var(--touch)); } }
[data-tight='2'] .drawing.strip { height: calc(.8 * var(--touch)); }
[data-tight='2'] .drawing.short { height: calc(1.5 * var(--touch)); }
[data-tight] .drawing.fill { min-height: calc(1.25 * var(--touch)); }
</style>
