<script setup lang="ts">
import { nextTick, ref, watch } from 'vue';
import { answer, question } from '../live.ts';
import type { Question } from '../messages.ts';

/** Over everything, an open sheet too. No button is the one that Enter presses, so that nobody says yes without reading. */
const dialog = ref<HTMLDialogElement>();
/** Its words stay while it goes. */
const shown = ref<Question>();
watch(question, async q => {
  if (q) shown.value = q;
  await nextTick();
  const d = dialog.value;
  if (q && !d?.open) { d?.showModal(); d?.focus(); } else if (!q && d?.open) d.close();
}, { immediate: true });
const press = (e: MouseEvent) => { if (e.target === dialog.value) answer(false); };
</script>

<template>
  <dialog ref="dialog" class="ask" role="alertdialog" tabindex="-1" aria-labelledby="ask-title" :aria-describedby="shown?.text ? 'ask-text' : undefined" @cancel.prevent="answer(false)" @close="answer(false)" @click="press">
    <div v-if="shown" class="ask-in">
      <h2 id="ask-title" class="type-headline">{{ shown.title }}</h2>
      <p v-if="shown.text" id="ask-text">{{ shown.text }}</p>
      <div class="ask-buttons">
        <button type="button" class="button" @click="answer(false)">{{ shown.no }}</button>
        <button type="button" class="button" :class="shown.destroys ? 'destroys' : 'primary'" @click="answer(true)">{{ shown.yes }}</button>
      </div>
    </div>
  </dialog>
</template>

<style>
.ask { position: fixed; inset: 0; width: min(calc(8 * var(--touch)), 100% - 2 * var(--space-xl)); max-height: calc(100dvh - 2 * var(--space-xl)); height: fit-content; margin: auto; padding: 0; overflow: auto; border: 1px solid var(--line); border-radius: var(--radius-panel); background: var(--surface); color: var(--text); outline: none; }
.ask::backdrop { background: color-mix(in srgb, var(--scrim) 55%, transparent); }
.ask-in { display: grid; gap: var(--space-m); padding: var(--space-xl); }
.ask-in p { color: var(--text-secondary); }
.ask-buttons { display: flex; flex-wrap: wrap; justify-content: end; gap: var(--space-s); margin-top: var(--space-s); }
.ask-buttons .button { flex: 1; }
.button.destroys { background: var(--off); color: var(--surface); }
@media (prefers-reduced-motion: no-preference) {
  .ask[open], .ask[open]::backdrop { animation: dim .15s; }
}
</style>
