<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { type Row, type TextFieldNode, defaults } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, read } from '../live.ts';

defineOptions({ inheritAttrs: false });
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

/** What it may become, while it is being typed in. */
const typing = ref(false);
const rows = computed(() => (typing.value && props.node.rows && read<Row[]>(props.node.rows)) || []);
const below = ref<HTMLElement>();
// On a phone the keyboard may be over them, and it may come only after them.
const uncover = () => below.value?.scrollIntoView({ block: 'nearest' });
watch(() => rows.value.length, n => { if (n) void nextTick(uncover); });
onMounted(() => visualViewport?.addEventListener('resize', uncover));
onBeforeUnmount(() => visualViewport?.removeEventListener('resize', uncover));

/** Going on to one of the rows with the keyboard isn't leaving. */
function leave(e: FocusEvent) {
  typing.value = !!below.value?.contains(e.relatedTarget as Node | null);
}
function pick(id: string) {
  hold(shown.value);
  typing.value = false;
  (document.activeElement as HTMLElement | null)?.blur();
  act(props.node.pick, { id });
}
</script>

<template>
  <label v-bind="$attrs" class="field" :class="{ tall: long }" @focusin="typing = true" @focusout="leave">
    <span class="name">{{ read(node.title) }}</span>
    <textarea v-if="long" class="line" rows="2" :value="shown" :placeholder="placeholder" autocomplete="off" @input="type" @blur="hold(shown)" />
    <input v-else v-bind="kind" class="line" :value="shown" :placeholder="placeholder" autocomplete="off" @input="type" @blur="hold(shown)" @keydown.enter="($event.target as HTMLInputElement).blur()" />
  </label>
  <!-- A press on a row must not end the typing before it counts. -->
  <ul v-if="rows.length" ref="below" class="list" @focusout="leave" @pointerdown.prevent @mousedown.prevent>
    <li v-for="r in rows" :key="r.id" class="item-of">
      <button type="button" class="item" @click="pick(r.id)">
        <span class="words"><span :class="{ leads: r.tone !== 'plain' }">{{ r.title }}</span><span v-if="r.detail" class="type-detail">{{ r.detail }}</span></span>
      </button>
    </li>
  </ul>
</template>

<style>
.line { flex: 1; min-width: 0; min-height: var(--touch); padding-inline: var(--space-m); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--background); color: var(--text); }
.line::placeholder { color: var(--text-muted); opacity: 1; }
.field.tall { flex-direction: column; align-items: stretch; gap: var(--space-s); }
.item .leads { color: var(--accent); }
textarea.line { flex: none; padding-block: var(--space-s); field-sizing: content; min-height: calc(2 * var(--touch)); max-height: 50dvh; resize: vertical; font: inherit; }
</style>
