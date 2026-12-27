<script setup lang="ts">
import { computed } from 'vue';
import type { ListNode, Row } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import Icon from './Icon.vue';

const props = defineProps<{ node: ListNode }>();
const rows = computed(() => read<Row[]>(props.node.items) ?? []);
</script>

<template>
  <ul v-if="rows.length" class="list">
    <li v-for="r in rows" :key="r.id" class="item-of">
      <component :is="node.action ? 'button' : 'div'" :type="node.action ? 'button' : undefined" class="item" :class="{ selected: r.selected }" :aria-current="r.selected || undefined" @click="act(node.action, { id: r.id })">
        <span v-if="r.tone !== 'plain'" class="dot" :class="`tone-${r.tone}`" />
        <span class="words"><span>{{ r.title }}</span><span v-if="r.detail" class="type-detail">{{ r.detail }}</span></span>
        <span v-if="r.badge" class="pill type-label">{{ r.badge }}</span>
        <span v-if="r.trailing" class="trailing type-value">{{ r.trailing }}</span>
        <Icon v-if="node.action && r.selected" name="check_mark" />
      </component>
    </li>
  </ul>
  <p v-else class="list none type-detail">{{ node.empty ? read(node.empty) : '' }}</p>
</template>

<style>
.list { min-width: 0; }
.item { position: relative; display: flex; align-items: center; gap: var(--space-m); width: 100%; min-height: calc(var(--touch) + var(--space-s)); padding: var(--space-s) var(--space-l); text-align: start; outline-offset: -3px; }
.item-of + .item-of .item::before { content: ''; position: absolute; top: 0; inset-inline: var(--space-l) 0; border-top: 1px solid var(--line); }
.item .words { flex: 1; }
.item > .icon { color: var(--accent); }
.item .trailing { flex: none; color: var(--text-secondary); }
.item:has(:focus-visible) { outline: 2px solid var(--accent); }
.dot { flex: none; width: var(--space-s); height: var(--space-s); border-radius: 50%; background: var(--tone); }
@media (hover: hover) { button.item:hover, label.item:hover { background: color-mix(in srgb, var(--text) 4%, transparent); } }
.list.none { padding: var(--space-m) var(--space-l); color: var(--text-muted); }
/* In a panel the panel has the margin, and a long list moves inside its own room. */
.panel > .list { min-height: calc(var(--touch) + 2 * var(--space-l)); overflow-y: auto; margin-inline: calc(-1 * var(--space-s)); scrollbar-width: thin; }
.panel > .list .item { padding-inline: var(--space-s); }
.panel > .list .item::before { inset-inline: var(--space-s) !important; }
.panel > .list.none { padding-block-start: 0; padding-inline: var(--space-s); }
/* On a page that scrolls as a whole a list is as tall as its rows. */
.scroll .panel > .list { min-height: 0; margin-block-start: calc(-1 * var(--space-s)); }
</style>
