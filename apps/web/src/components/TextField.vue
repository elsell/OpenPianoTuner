<script setup lang="ts">
import { computed } from 'vue';
import { type TextFieldNode, defaults } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

const props = defineProps<{ node: TextFieldNode }>();
const { shown, hold } = useHeld(() => read<string>(props.node.value));
const long = computed(() => read(props.node.long ?? defaults.textField.long));
const placeholder = computed(() => (props.node.placeholder ? read(props.node.placeholder) : undefined));

/** What a browser needs to know to show the right keyboard. It offers nobody's own details here, since these are a client's. */
const kinds = {
  plain: { type: 'text' }, name: { type: 'text', autocapitalize: 'words' }, phone: { type: 'tel' }, email: { type: 'email', autocapitalize: 'off' },
  address: { type: 'text', autocapitalize: 'words' }, code: { type: 'text', autocapitalize: 'characters', spellcheck: false }, search: { type: 'search' },
} as const;
const kind = computed(() => kinds[props.node.kind ?? defaults.textField.kind]);

function type(e: Event) {
  const { value } = e.target as HTMLInputElement | HTMLTextAreaElement;
  hold(value, true);
  act(props.node.action, { value });
}
</script>

<template>
  <label class="field" :class="{ tall: long }">
    <span class="name">{{ read(node.title) }}</span>
    <textarea v-if="long" class="line" rows="2" :value="shown" :placeholder="placeholder" autocomplete="off" @input="type" @blur="hold(shown)" />
    <input v-else v-bind="kind" class="line" :value="shown" :placeholder="placeholder" autocomplete="off" @input="type" @blur="hold(shown)" @keydown.enter="($event.target as HTMLInputElement).blur()" />
  </label>
</template>

<style>
.line { flex: 1; min-width: 0; min-height: var(--touch); padding-inline: var(--space-m); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--background); color: var(--text); }
.line::placeholder { color: var(--text-muted); opacity: 1; }
.field.tall { flex-direction: column; align-items: stretch; gap: var(--space-s); }
textarea.line { flex: none; padding-block: var(--space-s); field-sizing: content; min-height: calc(2 * var(--touch)); max-height: 50dvh; resize: vertical; font: inherit; }
</style>
