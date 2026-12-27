<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watchEffect } from 'vue';
import { read, ready, takeOver, trouble, visible } from '../live.ts';
import { area, close, link, pages, screens, tab } from '../route.ts';
import { said, saidOutside } from '../words.ts';
import Button from './Button.vue';
import Icon from './Icon.vue';
import ScreenView from './ScreenView.vue';
import Sheets from './Sheets.vue';

/** The tab's screen, and the pages opened from it, the newest in front. Those behind keep their place. */
const open = computed(() => [tab.value, ...pages.value]);
const views = ref<InstanceType<typeof ScreenView>[]>([]);
const press = (e: KeyboardEvent) => views.value.forEach(v => v.shortcut(e));
onMounted(() => addEventListener('keydown', press));
onBeforeUnmount(() => removeEventListener('keydown', press));
watchEffect(() => { document.title = said('page', { screen: read(screens[open.value.at(-1)!].title) }) || 'OpenTuner'; });
const again = () => location.reload();
</script>

<template>
  <div v-if="trouble === 'elsewhere' || trouble === 'broken'" class="stopped" role="alert">
    <template v-if="trouble === 'elsewhere'">
      <h1 class="type-title">{{ saidOutside('web-elsewhere') }}</h1>
      <p>{{ saidOutside('web-elsewhere-why') }}</p>
      <button type="button" class="button primary type-headline" @click="takeOver">{{ saidOutside('web-elsewhere-button') }}</button>
    </template>
    <template v-else>
      <h1 class="type-title">{{ saidOutside('web-stopped') }}</h1>
      <p>{{ saidOutside('web-stopped-why') }}</p>
      <button type="button" class="button primary type-headline" @click="again">{{ saidOutside('web-stopped-button') }}</button>
    </template>
  </div>
  <div v-else-if="ready" class="app" :class="{ alone: area.tabs.length < 2 }">
    <nav v-if="area.tabs.length > 1" class="tabs" :aria-label="said('screens')">
      <a v-for="t in area.tabs" :key="t.screen" :href="link(t.screen)" :aria-current="t.screen === tab ? 'page' : undefined"><Icon :name="t.icon" /><span class="type-label">{{ read(t.title) }}</span></a>
    </nav>
    <main class="tabbed">
      <p v-if="trouble === 'unsaved'" class="unsaved type-detail" role="alert">{{ saidOutside('web-no-room') }}</p>
      <ScreenView v-for="(id, i) in open" v-show="i === open.length - 1" ref="views" :key="id" :screen="screens[id]" heading="h1">
        <template #start>
          <button v-if="i" type="button" class="button quiet bare" :aria-label="said('back')" :title="said('back')" @click="close()"><Icon name="previous" /></button>
          <Button v-else-if="area.leave && visible(area.leave)" :node="{ ...area.leave, role: 'quiet' }" compact />
        </template>
      </ScreenView>
    </main>
    <Sheets />
  </div>
</template>

<style>
.app { display: grid; grid-template: minmax(0, 1fr) auto / minmax(0, 1fr); height: 100dvh; padding: env(safe-area-inset-top) env(safe-area-inset-right) 0 env(safe-area-inset-left); }
.tabbed { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.tabbed > .screen { flex: 1; height: auto; }
/* A page of rows stays as wide as it reads well, in the middle of a wide window. */
.tabbed > .form > :is(.head, .pinned, .body), .tabbed > .scroll > :is(.head, .pinned, .body) { padding-inline: max(var(--edge), (100% - 15 * var(--touch)) / 2); }
.unsaved { padding: var(--space-s) var(--edge); color: var(--off); }
.tabs { display: flex; order: 1; padding-bottom: env(safe-area-inset-bottom); border-top: 1px solid var(--line); }
.tabs a { display: flex; flex: 1; flex-direction: column; align-items: center; justify-content: center; gap: 2px; min-height: calc(var(--touch) + var(--space-s)); border-radius: var(--radius-control); color: var(--text-muted); text-decoration: none; outline-offset: -3px; }
.tabs a[aria-current] { color: var(--accent); }
@media (hover: hover) { .tabs a:not([aria-current]):hover { color: var(--text); } }
@media (min-width: 700px), (orientation: landscape) and (max-height: 499px) {
  .app { grid-template: minmax(0, 1fr) / auto minmax(0, 1fr); }
  .tabs { order: 0; flex-direction: column; justify-content: center; gap: var(--space-xs); width: calc(var(--touch) + 2 * var(--space-l)); padding: var(--space-s) var(--space-xs) max(var(--space-s), env(safe-area-inset-bottom)); border: 0; border-inline-end: 1px solid var(--line); }
  .tabs a { flex: 0 1 calc(var(--touch) + var(--space-l)); min-height: var(--touch); }
  .tabs a[aria-current] { background: color-mix(in srgb, var(--accent) 12%, transparent); }
}
/* A part of the app with one tab has nothing to choose from. */
.app.alone { grid-template: minmax(0, 1fr) / minmax(0, 1fr); padding-bottom: env(safe-area-inset-bottom); }
.stopped { display: grid; align-content: center; justify-items: center; gap: var(--space-m); height: 100dvh; padding: var(--space-xl); text-align: center; }
.stopped p { color: var(--text-secondary); }
</style>
