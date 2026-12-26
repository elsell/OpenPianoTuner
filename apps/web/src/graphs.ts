// What `graphs` tells the graphs inside it, and what they ask of it.
import type { ComputedRef, InjectionKey } from 'vue';

export type Graphs = {
  /** The graph that is zoomed in, or nothing. */
  zoomed: ComputedRef<string>;
  big: ComputedRef<boolean>;
  /** Only one graph shows, and the row of names says which. */
  alone: ComputedRef<boolean>;
  size: (name: string) => void;
  whole: () => void;
};
export const graphsKey: InjectionKey<Graphs> = Symbol('graphs');
/** Whether the graph around a drawing is zoomed in. */
export const zoomedKey: InjectionKey<ComputedRef<boolean>> = Symbol('zoomed');
