// One component for each thing in the catalogue. A missing or misspelt one doesn't compile.
import type { NodeType, ScreenNode } from '../generated/contract.ts';
import Badge from './Badge.vue';
import Banner from './Banner.vue';
import Button from './Button.vue';
import Choice from './Choice.vue';
import DateField from './DateField.vue';
import Drawing from './Drawing.vue';
import Empty from './Empty.vue';
import Graph from './Graph.vue';
import Graphs from './Graphs.vue';
import GroupedList from './GroupedList.vue';
import Hero from './Hero.vue';
import Link from './Link.vue';
import List from './List.vue';
import NumberField from './NumberField.vue';
import Panel from './Panel.vue';
import Photos from './Photos.vue';
import Reading from './Reading.vue';
import Row from './Row.vue';
import Section from './Section.vue';
import Slider from './Slider.vue';
import Split from './Split.vue';
import Stat from './Stat.vue';
import Status from './Status.vue';
import Text from './Text.vue';
import TextField from './TextField.vue';
import Tile from './Tile.vue';
import Tiles from './Tiles.vue';
import Toggle from './Toggle.vue';

type Draws<T extends NodeType> = new (...args: never[]) => { $props: { node: Extract<ScreenNode, { type: T }> } };

export const nodes: { [T in NodeType]: Draws<T> } = {
  row: Row, split: Split, panel: Panel, section: Section,
  text: Text, stat: Stat, badge: Badge, banner: Banner, empty: Empty, hero: Hero,
  button: Button, tiles: Tiles, tile: Tile, choice: Choice, toggle: Toggle, slider: Slider, numberField: NumberField, textField: TextField, dateField: DateField, link: Link, list: List, groupedList: GroupedList, photos: Photos,
  status: Status, reading: Reading, graphs: Graphs, graph: Graph, drawing: Drawing,
};
