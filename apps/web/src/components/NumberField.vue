<script setup lang="ts">
import { onMounted, ref, watch } from 'vue';
import type { NumberFieldNode } from '../generated/contract.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: NumberFieldNode }>();
const box = ref<HTMLInputElement>();
const now = () => read<number>(props.node.value);
/** While someone types, the field is theirs: "1.0" may be on its way to 1.05. */
const show = () => { if (box.value && document.activeElement !== box.value) box.value.value = String(now() ?? ''); };
onMounted(show);
watch(now, show);

/** What can be meant already counts while it is typed, so that a button pressed next goes by what is seen here. */
function typed() {
  const value = box.value!.valueAsNumber;
  if (Number.isFinite(value) && value >= read(props.node.min) && value <= read(props.node.max)) tell(value);
}
function finish() {
  const value = box.value!.valueAsNumber;
  const kept = Number.isFinite(value) ? Math.min(read(props.node.max), Math.max(read(props.node.min), value)) : now();
  tell(kept);
  box.value!.value = String(kept);
}
const tell = (value: number) => { if (value !== now()) act(props.node.action, { value }); };
</script>

<template>
  <label class="field">
    <span class="name">{{ read(node.title) }}</span>
    <span class="typed">
      <input ref="box" type="number" inputmode="decimal" class="type-value" :min="read(node.min)" :max="read(node.max)" :step="read(node.step)" @focus="box!.select()" @input="typed" @change="finish" @keydown.enter="box!.blur()" />
      <span v-if="node.unit">{{ read(node.unit) }}</span>
    </span>
  </label>
</template>

<style>
.typed { display: inline-flex; align-items: center; gap: var(--space-s); color: var(--text-secondary); }
.typed input { appearance: textfield; width: 6em; min-height: var(--touch); padding-inline: var(--space-m); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--background); color: var(--text); text-align: end; }
.typed input::-webkit-inner-spin-button { appearance: none; }
</style>
