<script setup lang="ts">
import { computed } from 'vue';
import type { GroupedListNode, Row } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import { said } from '../words.ts';
import Icon from './Icon.vue';

const props = defineProps<{ node: GroupedListNode }>();
const groups = computed(() => {
  const all: { head: Row; rows: Row[] }[] = [];
  for (const r of read<Row[]>(props.node.items) ?? []) {
    if (r.heading) all.push({ head: r, rows: [] });
    else all.at(-1)?.rows.push(r);
  }
  return all;
});
</script>

<template>
  <div v-if="groups.length" class="grouped">
    <section v-for="{ head, rows } in groups" :key="head.id" class="group">
      <h2>
        <button type="button" class="fold" :aria-expanded="head.selected" :aria-label="`${head.title}, ${head.selected ? said('open') : said('folded')}`" @click="act(node.action, { id: head.id })">
          <span class="words"><span class="type-headline">{{ head.title }} <span v-if="head.badge" class="pill type-label">{{ head.badge }}</span></span><span class="type-detail">{{ head.detail }}</span></span>
          <Icon name="down" />
        </button>
      </h2>
      <ul v-if="rows.length">
        <li v-for="r in rows" :key="r.id">
          <span v-if="r.badge" class="over type-label">{{ r.badge }}</span>
          <span dir="auto">{{ r.title }}</span>
          <span v-if="r.detail" class="type-detail" dir="auto">{{ r.detail }}</span>
        </li>
      </ul>
    </section>
  </div>
  <p v-else class="group type-detail">{{ node.empty ? read(node.empty) : '' }}</p>
</template>

<style>
.grouped { display: grid; gap: var(--space-m); }
.grouped > .group > * { padding: 0; }
.grouped h2 { margin: 0; }
.fold { display: flex; align-items: center; gap: var(--space-m); width: 100%; min-height: calc(var(--touch) + var(--space-s)); padding: var(--space-m) var(--space-l); text-align: start; outline-offset: -3px; }
.fold .words { flex: 1; display: grid; gap: var(--space-xs); min-width: 0; }
.fold .type-detail { color: var(--text-secondary); white-space: pre-line; }
/* While it is closed, the heading only hints at what is in it. */
.fold[aria-expanded='false'] .type-detail { display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 3; }
.fold .pill { --tone: var(--accent); margin-inline-start: var(--space-xs); }
.fold > .icon { color: var(--text-muted); }
.fold[aria-expanded='true'] > .icon { rotate: 180deg; }
.grouped ul { margin: 0; list-style: none; }
.grouped li { position: relative; display: grid; gap: var(--space-xs); padding: var(--space-m) var(--space-l); text-wrap: pretty; }
.grouped li::before { content: ''; position: absolute; top: 0; inset-inline: var(--space-l) 0; border-top: 1px solid var(--line); }
.grouped li > .type-detail { color: var(--text-secondary); }
.grouped .over { color: var(--accent); }
@media (hover: hover) { .fold:hover { background: color-mix(in srgb, var(--text) 4%, transparent); } }
</style>
