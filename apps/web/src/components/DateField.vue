<script setup lang="ts">
import type { DateFieldNode } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: DateFieldNode }>();
const { shown, hold } = useHeld(() => read<string>(props.node.value));

function pick(e: Event) {
  const { value } = e.target as HTMLInputElement;
  hold(value);
  act(props.node.action, { value });
}
</script>

<template>
  <label class="field">
    <span class="name">{{ read(node.title) }}</span>
    <span class="day">
      <span v-if="!shown" class="aside">{{ read(node.empty) }}</span>
      <input type="date" :class="{ none: !shown }" :value="shown" min="1900-01-01" max="2999-12-31" @change="pick" />
    </span>
  </label>
</template>

<style>
/* The name goes on to a second line sooner than the day is cut off. */
.field > .name:has(+ .day) { flex: 0 1 auto; }
.day { flex: 1 0 auto; display: inline-flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 0 var(--space-s); }
.day input { min-height: var(--touch); padding-inline: var(--space-m); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--background); color: var(--text); font: inherit; }
/* Without a day, the words beside it say so, and the pattern to fill in stays out of the way until it is used. */
.day input.none:not(:focus)::-webkit-datetime-edit { display: none; }
.day input.none:not(:focus) { padding-inline: var(--space-s); }
</style>
