<script setup lang="ts">
import { type Component, computed } from 'vue';
import { useRefit } from '../fit.ts';
import type { ScreenNode } from '../generated/contract.ts';
import { visible } from '../live.ts';
import { nodes } from './nodes.ts';

const props = defineProps<{ node: ScreenNode }>();
const is = computed(() => nodes[props.node.type] as Component);
useRefit();
</script>

<template>
  <component :is="is" v-if="visible(node)" :node="node" :class="{ grow: node.grow }" :data-yields="node.yields" :style="node.grow ? { '--grow': node.grow } : undefined" />
</template>
