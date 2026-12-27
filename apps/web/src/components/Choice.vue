<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useId } from 'vue';
import { type ChoiceNode, defaults } from '../generated/contract.ts';
import { useHeld } from '../held.ts';
import { act, optionsOf, read } from '../live.ts';
import { language, said } from '../words.ts';
import Icon from './Icon.vue';

const props = defineProps<{ node: ChoiceNode }>();
const id = useId();
const style = computed(() => props.node.style ?? defaults.choice.style);
const options = computed(() => optionsOf(props.node.options));
const { shown, hold } = useHeld(() => read<string>(props.node.value));
const title = computed(() => (props.node.title ? read(props.node.title) : undefined));
const label = computed(() => title.value ?? new Intl.ListFormat(language.value, { type: 'disjunction' }).format(options.value.map(o => o.title)));

/** Where a list has less height than it needs, the picked one is in view. */
const list = ref<HTMLElement>();
const watcher = new ResizeObserver(() => {
  const box = list.value;
  const picked = box?.querySelector<HTMLElement>('label:has(:checked)');
  if (box && picked) box.scrollTop = picked.offsetTop - (box.clientHeight - picked.offsetHeight) / 2;
});
onMounted(() => { if (list.value && style.value === 'list') watcher.observe(list.value); });
onBeforeUnmount(() => watcher.disconnect());

function pick(e: Event) {
  const value = (e.target as HTMLInputElement | HTMLSelectElement).value;
  hold(value);
  act(props.node.action, { value });
}
</script>

<template>
  <label v-if="style === 'menu'" class="choice menu" :class="{ field: title }">
    <span v-if="title" class="name">{{ title }}</span>
    <span class="select">
      <select :aria-label="title ? undefined : said('choose')" @change="pick">
        <option v-for="o in options" :key="o.id" :value="o.id" :selected="o.id === shown">{{ o.title }}</option>
      </select>
      <Icon name="down" />
    </span>
  </label>
  <div v-else ref="list" class="choice" :class="[style, { field: title && style === 'segmented' }]">
    <span v-if="title" class="name">{{ title }}</span>
    <div role="radiogroup" :aria-label="label" class="options">
      <label v-for="o in options" :key="o.id" :class="{ item: style === 'list' }">
        <input type="radio" class="unseen" :name="id" :value="o.id" :checked="o.id === shown" @change="pick" />
        <template v-if="style === 'segmented'">{{ o.title }}</template>
        <template v-else>
          <span v-if="style === 'tiles'" class="type-headline">{{ o.title }}</span>
          <span v-if="style === 'tiles' && o.detail" class="type-detail">{{ o.detail }}</span>
          <template v-if="style === 'list'"><span class="words"><span>{{ o.title }}</span><span v-if="o.detail" class="type-detail">{{ o.detail }}</span></span>
          <Icon name="check_mark" /></template>
        </template>
      </label>
    </div>
  </div>
</template>

<style>
.select { position: relative; display: inline-flex; min-width: 0; align-items: center; }
.select select { appearance: none; min-width: 0; max-width: 100%; min-height: var(--touch); padding-inline: var(--space-s) calc(var(--space-xl) + var(--space-xs)); border-radius: var(--radius-control); text-overflow: ellipsis; cursor: pointer; }
.select .icon { position: absolute; inset-inline-end: var(--space-xs); color: var(--text-muted); pointer-events: none; }
.select option { background: var(--surface); color: var(--text); }
.menu:not(.field) select { background: var(--surface); }
.menu.field select { color: var(--text-secondary); text-align: end; text-align-last: end; }
@media (hover: hover) { .select:hover select { background: var(--surface-sunken); } }

.segmented .options { display: flex; padding: 2px; border-radius: var(--radius-control); background: var(--surface-sunken); }
.segmented label { position: relative; display: grid; flex: 1 1 auto; place-items: center; min-height: calc(var(--touch) - 8px); padding: 0 var(--space-m); border-radius: calc(var(--radius-control) - 2px); color: var(--text-secondary); font: var(--type-label); text-align: center; white-space: nowrap; cursor: pointer; }
/* Drawn slimmer than a finger, but not harder to hit. */
.segmented label::after { content: ''; position: absolute; inset: calc((100% - var(--touch)) / 2) 0; }
.segmented label:has(:checked) { background: var(--surface); color: var(--text); box-shadow: 0 0 0 1px var(--line); }
.segmented label:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 1px; }
[data-tight='2'] .segmented label { min-height: calc(var(--touch) - 12px); }
.row > .segmented:not(.grow) { flex: none; }
.segmented.field > .options { flex: 1; margin-inline-start: auto; max-width: calc(5 * var(--touch)); }
/* Straight on the page, not in a panel. */
.part > .segmented .options { background: color-mix(in srgb, var(--line) 50%, var(--surface-sunken)); }

/* A few to hit without looking for them. */
.tiles .options { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(2.3 * var(--touch)), 1fr)); gap: var(--space-s); }
.tiles > .name { display: block; margin-bottom: var(--space-s); }
.tiles label { display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: calc(1.4 * var(--touch)); padding: var(--space-s); border: 1px solid var(--line); border-radius: var(--radius-control); background: var(--surface-sunken); text-align: center; overflow-wrap: anywhere; cursor: pointer; }
.tiles label > * { display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 2; }
.tiles .type-detail { color: var(--text-secondary); }
.tiles label:has(:checked) { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, var(--surface)); box-shadow: inset 0 0 0 1px var(--accent); }
.tiles label:has(:checked) .type-headline { color: var(--accent); }
.tiles label:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 1px; }
@media (hover: hover) { .tiles label:hover { border-color: var(--text-muted); } .tiles label:has(:checked):hover { border-color: var(--accent); } }

.choice.list { position: relative; }
.choice.list .options { display: flex; flex-direction: column; }
.choice.list > .name { display: block; padding: var(--space-m) var(--space-l) 0; }
.choice.list .icon { color: var(--accent); visibility: hidden; }
.choice.list label:has(:checked) .icon { visibility: visible; }
.choice.list label { cursor: pointer; }
.choice.list .type-detail { white-space: pre-line; }
.panel > .choice.list { margin-inline: calc(-1 * var(--space-s)); }
.panel > .choice.list .item { padding-inline: var(--space-s); border-radius: var(--radius-control); }
.panel > .choice.list .item:has(:checked) { background: var(--surface-sunken); }
</style>
