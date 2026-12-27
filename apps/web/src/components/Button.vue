<script setup lang="ts">
import { computed } from 'vue';
import { type ButtonNode, defaults } from '../generated/contract.ts';
import { act, read } from '../live.ts';
import { useRefit } from '../fit.ts';
import { said } from '../words.ts';
import Icon from './Icon.vue';

const props = defineProps<{ node: ButtonNode; /** Its icon says enough here. */ compact?: boolean }>();
useRefit(); // its words may no longer fit the bar
const icon = computed(() => (props.node.icon ? read(props.node.icon) : undefined));
const fill = computed(() => read(props.node.fill ?? defaults.button.fill));
const bare = computed(() => !!icon.value && (props.compact || (props.node.iconOnly ?? defaults.button.iconOnly)));
const active = computed(() => read(props.node.active ?? defaults.button.active));
const dot = computed(() => read(props.node.dot ?? defaults.button.dot));
/** A title that changes already says which way the button is, and a screen reader shouldn't hear it twice. */
const pressed = computed(() => (props.node.active && 'text' in props.node.title ? active.value : undefined));
</script>

<template>
  <button
    type="button"
    class="button type-headline"
    :class="[node.role ?? defaults.button.role, { bare, fill, active, waits: dot }]"
    :disabled="!read(node.enabled ?? defaults.button.enabled)"
    :aria-pressed="pressed"
    :aria-label="bare ? read(node.title) : undefined"
    :aria-description="dot ? said('waiting') : undefined"
    :title="bare ? read(node.title) : undefined"
    @click="act(node.action)"
  >
    <Icon v-if="icon" :name="icon" />
    <span v-if="!bare || compact" :class="{ spare: bare }">{{ read(node.title) }}</span>
  </button>
</template>

<style>
.button { display: inline-flex; align-items: center; justify-content: center; gap: var(--space-s); min-width: var(--touch); min-height: var(--touch); padding: var(--space-xs) var(--space-l); border-radius: var(--radius-control); background: var(--surface-sunken); color: var(--text); text-align: center; }
.button.bare { padding-inline: var(--space-s); }
.button.fill { padding-inline: var(--space-s); }
.button.primary { background: var(--accent); color: var(--on-accent); }
.button.quiet { background: none; color: var(--text-secondary); font: var(--type-detail); }
.button.destructive { color: var(--off); }
.button.active { background: var(--inverse); color: var(--on-inverse); }
.button.quiet.active { background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent); }
/* Listening: the same button, quieter, because now the sound is what matters. */
.button.primary.active { background: color-mix(in srgb, var(--accent) 16%, var(--surface)); color: var(--accent); }
/* Something waits behind it. */
.button.waits { position: relative; white-space: nowrap; }
.button.waits::after { content: ""; position: absolute; top: var(--space-s); inset-inline-end: var(--space-s); width: var(--space-s); height: var(--space-s); border-radius: 50%; background: var(--off); }
.button:disabled { background: var(--surface-sunken); color: var(--text-muted); }
/* Beside the title, words join the icons when the window has room. */
.spare { display: none; }
@container head (min-width: 900px) { .spare { display: inline; } .button.bare:has(.spare) { padding-inline: var(--space-m); } }
@media (hover: hover) {
  .button:not(:disabled):hover { box-shadow: inset 0 0 0 100vmax color-mix(in srgb, var(--text) 6%, transparent); }
}
.button:not(:disabled):active { box-shadow: inset 0 0 0 100vmax color-mix(in srgb, var(--text) 12%, transparent); }
</style>
