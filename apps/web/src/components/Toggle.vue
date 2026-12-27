<script setup lang="ts">
import type { ToggleNode } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: ToggleNode }>();
const { shown, hold } = useHeld(() => read<boolean>(props.node.value));

function flip(e: Event) {
  const value = (e.target as HTMLInputElement).checked;
  hold(value);
  act(props.node.action, { value });
}
</script>

<template>
  <label class="toggle field">
    <span class="words"><span>{{ read(node.title) }}</span><span v-if="node.detail" class="type-detail">{{ read(node.detail) }}</span></span>
    <input type="checkbox" role="switch" :checked="shown" @change="flip" />
  </label>
</template>

<style>
.toggle { cursor: pointer; }
.toggle .words { padding-block: var(--space-xs); }
.toggle input { --knob: calc(var(--space-xl) - 2px); appearance: none; flex: none; width: calc(2 * var(--knob) + 4px); height: calc(var(--knob) + 4px); margin: 0; padding: 2px; border-radius: 100vmax; background: var(--text-muted); cursor: pointer; }
.toggle input::before { content: ''; display: block; width: var(--knob); height: var(--knob); border-radius: 50%; background: var(--background); }
.toggle input:checked { background: var(--accent); }
.toggle input:checked::before { background: var(--on-accent); transform: translateX(100%); }
.toggle input:dir(rtl):checked::before { transform: translateX(-100%); }
@media (prefers-reduced-motion: no-preference) { .toggle input, .toggle input::before { transition: background-color .15s, transform .15s; } }
</style>
