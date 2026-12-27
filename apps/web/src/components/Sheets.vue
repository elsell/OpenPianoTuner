<script setup lang="ts">
import { nextTick, ref, watch } from 'vue';
import { read } from '../live.ts';
import { close, screens, sheets } from '../route.ts';
import { said } from '../words.ts';
import Icon from './Icon.vue';
import ScreenView from './ScreenView.vue';

/** One dialog holds every open sheet, the newest in front. Those behind keep their place. */
const dialog = ref<HTMLDialogElement>();
const cameFrom: (HTMLElement | null)[] = [];

watch(sheets, async (now, before) => {
  for (let i = before?.length ?? 0; i < now.length; i++) cameFrom[i] = document.activeElement as HTMLElement | null;
  await nextTick();
  const d = dialog.value;
  if (!d) return;
  if (now.length && !d.open) d.showModal();
  else if (!now.length && d.open) d.close();
  if (now.length > (before?.length ?? 0)) d.focus();
  else cameFrom[now.length]?.focus();
}, { immediate: true });

const closeAll = () => close(sheets.value.length);
const press = (e: MouseEvent) => { if (e.target === dialog.value) closeAll(); };
</script>

<template>
  <!-- A second Escape closes the dialog without asking, and then `close` is all we hear of it. -->
  <dialog ref="dialog" class="sheet" :class="{ half: sheets.length && screens[sheets.at(-1)!].opensAs === 'halfSheet' }" tabindex="-1" :aria-label="sheets.length ? read(screens[sheets.at(-1)!].title) : undefined" @cancel.prevent="close()" @close="closeAll" @click="press">
    <ScreenView v-for="(id, i) in sheets" v-show="i === sheets.length - 1" :key="id" :screen="screens[id]" heading="h1">
      <template v-if="i" #start><button type="button" class="button quiet bare" :aria-label="said('back')" :title="said('back')" @click="close()"><Icon name="previous" /></button></template>
      <template #end><button type="button" class="button quiet bare" :aria-label="said('close')" :title="said('close')" @click="closeAll"><Icon name="close" /></button></template>
    </ScreenView>
  </dialog>
</template>

<style>
.sheet { position: fixed; inset: auto 0 0; width: 100%; max-width: none; height: calc(100dvh - var(--touch) - env(safe-area-inset-top)); max-height: none; margin: 0; padding: 0 0 env(safe-area-inset-bottom); overflow: hidden; border: 1px solid var(--line); border-width: 1px 0 0; border-radius: var(--radius-panel) var(--radius-panel) 0 0; background: var(--background); color: var(--text); outline: none; }
.sheet::backdrop { background: color-mix(in srgb, var(--scrim) 55%, transparent); }
.sheet .head { border-bottom: 1px solid var(--line); }
.sheet .body { padding-top: var(--space-l); }
@media (min-width: 700px) {
  .sheet { inset: 0; width: calc(13 * var(--touch)); height: min(calc(17 * var(--touch)), 100dvh - 2 * var(--space-xl)); margin: auto; padding: 0; border-width: 1px; border-radius: var(--radius-panel); }
  .sheet .head { padding-block: var(--space-s); padding-inline-end: var(--space-s); }
  .sheet .names:has(p) .title { font: var(--type-headline); }
}
/* What is behind stays in view while this one is used. */
.sheet.half { height: 55dvh; }
.sheet.half::backdrop { background: none; }
.sheet.half { box-shadow: 0 0 var(--space-xl) color-mix(in srgb, var(--scrim) 30%, transparent); }
@media (min-width: 700px) { .sheet.half { width: calc(9 * var(--touch)); height: min(calc(15 * var(--touch)), 100dvh - 2 * var(--space-l)); margin-block: auto var(--space-l); margin-inline: auto var(--space-l); } }
@media (prefers-reduced-motion: no-preference) {
  .sheet[open] { animation: rise .22s cubic-bezier(.2, .8, .2, 1); }
  .sheet[open]::backdrop { animation: dim .22s; }
  @keyframes rise { from { opacity: 0; transform: translateY(var(--space-xl)); } }
  @keyframes dim { from { opacity: 0; } }
}
</style>
