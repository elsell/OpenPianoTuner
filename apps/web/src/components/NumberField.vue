<script setup lang="ts">
import type { NumberFieldNode } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: NumberFieldNode }>();
const { shown, hold } = useHeld(() => read<number>(props.node.value));

function commit(e: Event) {
  const box = e.target as HTMLInputElement;
  const typed = box.valueAsNumber;
  const value = Number.isFinite(typed) ? Math.min(read(props.node.max), Math.max(read(props.node.min), typed)) : read<number>(props.node.value);
  box.value = String(value);
  if (value === read<number>(props.node.value)) return;
  hold(value);
  act(props.node.action, { value });
}
</script>

<template>
  <label class="field">
    <span class="name">{{ read(node.title) }}</span>
    <span class="typed">
      <input type="number" inputmode="decimal" class="type-value" :min="read(node.min)" :max="read(node.max)" :step="read(node.step)" :value="shown" @change="commit" @keydown.enter="($event.target as HTMLInputElement).blur()" />
      <span v-if="node.unit">{{ read(node.unit) }}</span>
    </span>
  </label>
</template>

<style>
.typed { display: inline-flex; align-items: center; gap: var(--space-s); color: var(--text-secondary); }
.typed input { appearance: textfield; width: 6em; min-height: var(--touch); padding-inline: var(--space-m); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--background); color: var(--text); text-align: end; }
.typed input::-webkit-inner-spin-button { appearance: none; }
</style>
