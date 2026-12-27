<script setup lang="ts">
import { computed } from 'vue';
import type { ReadingNode, Tone } from '../generated/contract.ts';
import { read } from '../live.ts';

const props = defineProps<{ node: ReadingNode }>();
const cents = computed(() => read<string>(props.node.cents));
</script>

<template>
  <div class="reading" :class="{ long: cents.length > 5, named: read(node.letter).length > 1 }">
    <p class="note type-note" :class="`tone-${read<Tone>(node.noteTone)}`">
      <span class="letter" :class="{ nothing: !read(node.letter) }">{{ read<string>(node.letter) || "–" }}</span>
      <span class="marks"><span>{{ read<string>(node.accidental) }}</span><span>{{ read<string>(node.octave) }}</span></span>
    </p>
    <div class="off">
      <p class="cents type-reading" :class="`tone-${read<Tone>(node.centsTone)}`"><span :class="{ nothing: !cents }">{{ cents || "–" }}</span></p>
      <p class="type-detail">{{ read<string>(node.detail) }}</p>
    </div>
  </div>
</template>

<style>
/* The note and the cents are the instrument's dial: as big as the room allows, never two lines. */
.reading { container: reading / inline-size; display: grid; grid-template-columns: auto 1fr; align-items: center; gap: var(--space-l); white-space: nowrap; }
.note, .cents { display: flex; }
.note { direction: ltr; color: var(--tone); }
.note > span, .cents > span { font-size: min(calc(1em * var(--size, 1)), var(--most)); }
.note { --most: 28cqi; }
/* Sol takes more room than G. */
.named .note { --most: 21cqi; }
.cents { --most: 15.5cqi; }
.long .cents { --most: 12.5cqi; }
.note .marks { display: flex; flex-direction: column; justify-content: space-between; margin-inline-start: .04em; }
.note .marks > span { font-size: min(.42em, 12cqi); line-height: 1; min-height: 1em; font-weight: 600; }
.note .marks > :last-child { color: var(--text-secondary); }
/* The dashes keep the room of what will stand there, but not its weight. */
.letter.nothing { scale: .4; transform-origin: 0 50%; }
.cents .nothing { scale: .6; transform-origin: 100% 50%; }
.cents:dir(rtl) .nothing { transform-origin: 0 50%; }
.off { min-width: 0; justify-self: end; text-align: end; }
.cents { justify-content: flex-end; color: var(--tone); }
.off .type-detail { white-space: normal; text-wrap: balance; min-height: 1.35em; color: var(--text-secondary); font-variant-numeric: tabular-nums; }
.long .cents > span { --size: .8; }
@container reading (min-width: 440px) { .long .cents > span { --size: 1; } }
@media (min-height: 700px) {
  @container reading (min-width: 480px) { .note > span { --size: 1.35; } .cents > span, .long .cents > span { --size: 1.3; } }
}
@media (min-height: 860px) {
  @container reading (min-width: 620px) { .note > span { --size: 1.8; } .cents > span, .long .cents > span { --size: 1.7; } }
}
[data-tight='2'] .note > span { --size: .78; }
[data-tight='2'] .cents > span { --size: .84; }
[data-tight='2'] .long .cents > span { --size: .72; }
</style>
