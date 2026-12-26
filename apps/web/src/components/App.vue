<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watchEffect } from 'vue';
import { ready, takeOver, trouble } from '../live.ts';
import { link, screens, tab, tabs } from '../route.ts';
import Icon from './Icon.vue';
import ScreenView from './ScreenView.vue';
import Sheets from './Sheets.vue';

const view = ref<InstanceType<typeof ScreenView>>();
const press = (e: KeyboardEvent) => view.value?.shortcut(e);
onMounted(() => addEventListener('keydown', press));
onBeforeUnmount(() => removeEventListener('keydown', press));
watchEffect(() => { document.title = `${tabs.find(t => t.screen === tab.value)?.title} - OpenTuner`; });
const again = () => location.reload();
</script>

<template>
  <div v-if="trouble === 'elsewhere' || trouble === 'broken'" class="stopped" role="alert">
    <template v-if="trouble === 'elsewhere'">
      <h1 class="type-title">OpenTuner is open in another tab</h1>
      <p>Only one can listen and save at a time.</p>
      <button type="button" class="button primary type-headline" @click="takeOver">Use it here</button>
    </template>
    <template v-else>
      <h1 class="type-title">OpenTuner stopped</h1>
      <p>Everything saved so far is still on this device.</p>
      <button type="button" class="button primary type-headline" @click="again">Start again</button>
    </template>
  </div>
  <div v-else-if="ready" class="app">
    <nav class="tabs" aria-label="Screens">
      <a v-for="t in tabs" :key="t.screen" :href="link(t.screen)" :aria-current="t.screen === tab ? 'page' : undefined"><Icon :name="t.icon" /><span class="type-label">{{ t.title }}</span></a>
    </nav>
    <main class="tabbed">
      <p v-if="trouble === 'unsaved'" class="unsaved type-detail" role="alert">This browser has no room to save. Export this piano in Settings, then free some space.</p>
      <ScreenView ref="view" :key="tab" :screen="screens[tab]" heading="h1" />
    </main>
    <Sheets />
  </div>
</template>

<style>
.app { display: grid; grid-template: minmax(0, 1fr) auto / minmax(0, 1fr); height: 100dvh; padding: env(safe-area-inset-top) env(safe-area-inset-right) 0 env(safe-area-inset-left); }
.tabbed { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.tabbed > .screen { flex: 1; height: auto; }
.unsaved { padding: var(--space-s) var(--edge); color: var(--off); }
.tabs { display: flex; order: 1; padding-bottom: env(safe-area-inset-bottom); border-top: 1px solid var(--line); }
.tabs a { display: flex; flex: 1; flex-direction: column; align-items: center; justify-content: center; gap: 2px; min-height: calc(var(--touch) + var(--space-s)); border-radius: var(--radius-control); color: var(--text-muted); text-decoration: none; outline-offset: -3px; }
.tabs a[aria-current] { color: var(--accent); }
@media (hover: hover) { .tabs a:not([aria-current]):hover { color: var(--text); } }
@media (min-width: 700px), (orientation: landscape) and (max-height: 499px) {
  .app { grid-template: minmax(0, 1fr) / auto minmax(0, 1fr); }
  .tabs { order: 0; flex-direction: column; justify-content: center; gap: var(--space-xs); width: calc(var(--touch) + 2 * var(--space-l)); padding: var(--space-s) var(--space-xs) max(var(--space-s), env(safe-area-inset-bottom)); border: 0; border-right: 1px solid var(--line); }
  .tabs a { flex: 0 1 calc(var(--touch) + var(--space-l)); min-height: var(--touch); }
  .tabs a[aria-current] { background: color-mix(in srgb, var(--accent) 12%, transparent); }
}
.stopped { display: grid; align-content: center; justify-items: center; gap: var(--space-m); height: 100dvh; padding: var(--space-xl); text-align: center; }
.stopped p { color: var(--text-secondary); }
</style>
