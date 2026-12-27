<script setup lang="ts">
import { computed, ref } from 'vue';
import { useFit } from '../fit.ts';
import type { ButtonNode, Screen } from '../generated/contract.ts';
import { act, read, visible } from '../live.ts';
import { said } from '../words.ts';
import Button from './Button.vue';
import Icon from './Icon.vue';
import Node from './Node.vue';

const props = defineProps<{ screen: Screen; heading: string }>();
const body = ref<HTMLElement>();
const title = computed(() => read(props.screen.title));
useFit(body, () => props.screen.layout === 'fixed');

/** The left and right arrows press the control bar's own arrows, and space its main button, from anywhere that has no use for them. */
function shortcut(e: KeyboardEvent) {
  const on = e.target as HTMLElement;
  if (e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || on.closest('dialog, input, select, textarea, [contenteditable]')) return;
  const buttons = props.screen.bar.filter((n): n is ButtonNode => n.type === 'button');
  const icon = { ArrowLeft: 'previous', ArrowRight: 'next' }[e.key];
  const hit = icon ? buttons.find(b => b.icon === icon && !b.fill) : e.key === ' ' && !on.closest('button, a, [role=button]') ? buttons.find(b => b.role === 'primary') : undefined;
  if (!hit) return;
  e.preventDefault();
  act(hit.action);
}
defineExpose({ shortcut });
</script>

<template>
  <div class="screen" :class="[screen.layout, { barred: screen.bar.length }]">
    <header class="head">
      <slot name="start" />
      <div class="names">
        <component :is="heading" class="type-title">
          <button v-if="screen.titleOpens" type="button" class="title" @click="act({ do: 'app.open', screen: screen.titleOpens })"><span>{{ title }}</span><Icon name="down" /></button>
          <span v-else class="title">{{ title }}</span>
        </component>
        <p v-if="screen.subtitle" class="type-detail">{{ read(screen.subtitle) }}</p>
      </div>
      <div class="tools">
        <template v-for="b in screen.toolbar" :key="b.id"><Button v-if="visible(b)" :node="{ ...b, role: b.role ?? 'quiet' }" compact /></template>
        <slot name="end" />
      </div>
    </header>
    <div v-if="screen.top.length" class="pinned"><div class="group"><Node v-for="n in screen.top" :key="n.id" :node="n" /></div></div>
    <div ref="body" class="body"><Node v-for="n in screen.body" :key="n.id" :node="n" /></div>
    <div v-if="screen.bar.length" class="bar" role="toolbar" :aria-label="said('controls')"><Node v-for="n in screen.bar" :key="n.id" :node="n" /></div>
  </div>
</template>

<style>
.screen { display: grid; grid-template: auto minmax(0, 1fr) auto / minmax(0, 1fr); min-height: 0; height: 100%; }
/* What stays in sight while the body scrolls under it. */
.screen:has(> .pinned) { grid-template-rows: auto auto minmax(0, 1fr) auto; }
.pinned { padding: var(--space-l) var(--edge) var(--space-m); border-bottom: 1px solid var(--line); }
.head { container: head / inline-size; display: flex; align-items: center; gap: var(--space-s); min-height: calc(var(--touch) + var(--space-s)); padding: var(--space-xs) var(--space-s) var(--space-xs) var(--edge); }
.names { flex: 1; }
.names, .names > * { min-width: 0; }
.names p { overflow: hidden; color: var(--text-muted); text-overflow: ellipsis; white-space: nowrap; }
.title { display: flex; align-items: center; gap: var(--space-xs); max-width: 100%; font: inherit; }
.title span, span.title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
span.title { display: block; }
.title .icon { width: .8em; height: .8em; color: var(--text-muted); }
.names:has(p) .title { font: var(--type-headline); }
.tools { display: flex; flex: none; }

.body { min-height: 0; padding: var(--space-xs) var(--edge) var(--space-m); }
.fixed > .body { display: flex; flex-direction: column; gap: var(--space-m); overflow: hidden; }
.fixed > .body > * { flex: none; }
.fixed > .body > .grow { flex: var(--grow) 1 0px; }
.fixed > .body > .split { min-height: 0; }
.fixed > .body[data-tight] { gap: var(--space-s); padding-bottom: var(--space-s); }
.fixed > .body[data-over] { overflow-y: auto; }
.fixed .part > * { flex: none; }
.fixed .part > .grow { flex: var(--grow) 1 0px; }
/* A long list of choices gives its height up before anything else has to. */
.fixed .panel:has(> .choice.list) { flex: 0 1 auto; min-height: calc(3.5 * var(--touch)); }
.fixed .panel > .choice.list { flex: 0 1 auto; min-height: 0; overflow-y: auto; scrollbar-width: thin; }
[data-aside] { display: none !important; }

.scroll > .body, .form > .body { overflow-y: auto; overscroll-behavior: contain; padding-bottom: var(--space-xl); }
.scroll > .body { display: flex; flex-direction: column; gap: var(--space-l); }
.form > .body { display: flex; flex-direction: column; gap: var(--space-xl); }
.scroll > .body > *, .form > .body > * { flex: none; }

/* A page of words on a wide window keeps to a width that is easy to read. */
.tabbed :is(.scroll, .form) { --edge: max(var(--space-m), calc((100% - 46rem) / 2)); }

/* From left to right in every language: its arrows go down and up the keyboard. */
.bar { direction: ltr; display: flex; justify-content: center; gap: var(--space-s); padding: 0 var(--edge) var(--space-s); }
.bar > .button { gap: var(--space-xs); min-height: calc(var(--touch) + var(--space-s)); white-space: nowrap; }
.bar > .button:not(.primary, .active) { background: var(--surface); }
.bar > .button.fill { flex: 1 1 0; }
.bar[data-long] > .button { padding-inline: var(--space-xs); font: var(--type-detail); font-weight: 600; white-space: normal; hyphens: auto; overflow-wrap: anywhere; }

@media (min-width: 700px) {
  .head { padding-block: var(--space-m) var(--space-s); padding-inline-end: calc(var(--edge) - var(--space-s)); }
  .names { display: flex; align-items: baseline; gap: var(--space-m); }
  .names:has(p) .title { font: var(--type-title); }
  .bar { padding-block-end: var(--space-l); }
  .bar > .button { gap: var(--space-s); }
  .bar > .button.fill { max-width: calc(5 * var(--touch)); }
  .bar > .button.bare { min-width: calc(var(--touch) + var(--space-l)); }
}
/* A phone on its side has width to spare and no height: the controls go under the right thumb. */
@media (orientation: landscape) and (max-height: 499px) {
  .tabbed .screen { grid-template: auto minmax(0, 1fr) / minmax(0, 1fr); }
  .tabbed .screen.barred { grid-template-columns: minmax(0, 1fr) auto; }
  .tabbed .head { grid-column: 1 / -1; min-height: var(--touch); padding-block: 0; }
  .tabbed .bar { flex-direction: column; justify-content: stretch; width: calc(2 * var(--touch) + var(--edge)); padding-block: var(--space-xs) var(--space-s); padding-inline: 0 var(--edge); }
  .tabbed .bar:dir(rtl) { padding-inline: var(--edge) 0; }
  .tabbed .bar > .button { flex: 1 1 0; flex-direction: column; gap: var(--space-xs); max-width: none; min-height: 0; padding: var(--space-xs); font: var(--type-label); }
  .tabbed .body { padding-bottom: var(--space-s); }
}
</style>
