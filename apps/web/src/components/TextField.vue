<script setup lang="ts">
import type { TextFieldNode } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: TextFieldNode }>();
const { shown, hold } = useHeld(() => read<string>(props.node.value));

function type(e: Event) {
  const { value } = e.target as HTMLInputElement;
  hold(value, true);
  act(props.node.action, { value });
}
</script>

<template>
  <label class="field">
    <span class="name">{{ read(node.title) }}</span>
    <input type="text" class="line" :value="shown" :placeholder="node.placeholder ? read(node.placeholder) : undefined" autocomplete="off" @input="type" @blur="hold(shown)" @keydown.enter="($event.target as HTMLInputElement).blur()" />
  </label>
</template>

<style>
.line { flex: 1; min-width: 0; min-height: var(--touch); padding-inline: var(--space-m); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--background); color: var(--text); }
.line::placeholder { color: var(--text-muted); opacity: 1; }
</style>
