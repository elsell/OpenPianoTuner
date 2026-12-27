import { type Design, type Prop, type StateType, pascal } from './model.ts';

const HEAD = '// Generated from design/. Change it there, then run `npm run generate`.\n';
const scalar: Record<string, string> = { text: 'string', bool: 'boolean', int: 'number', number: 'number', tone: 'Tone', icon: 'IconName' };
const stateType = (t: StateType) => (t === 'rows' ? 'Row[]' : t === 'options' ? 'Option[]' : scalar[t]);
const union = (w: string[]) => w.map(x => `'${x}'`).join(' | ');

function propType(p: Prop): string {
  switch (p.kind) {
    case 'words': return p.type!;
    case 'space': return 'Space';
    case 'action': return 'ActionCall';
    case 'screen': return 'ScreenId';
    case 'drawing': return 'DrawingName';
    case 'rows': return 'Bind';
    case 'options': return 'Bind | FixedOption[]';
    case 'text': return p.code ? 'string' : p.bound ? 'Bind' : 'Wording';
    default: return p.bound ? 'Bind' : `Bind | ${scalar[p.kind]}`;
  }
}

export function typescript(d: Design, appTexts: string[]): string {
  const words = d.components.flatMap(c => c.props.filter(p => p.kind === 'words'));
  return `${HEAD}
export type Tone = ${union(Object.keys(d.tokens.tones))};
export type Space = ${union(Object.keys(d.tokens.space))};
export type IconName = ${union(Object.keys(d.tokens.icons))};
export type ScreenId = ${union(d.screens.map(s => s.id))};
export type DrawingName = ${union(d.drawings)};
${words.map(p => `export type ${p.type} = ${union(p.words!)};`).join('\n')}

export type Row = { ${Object.entries(d.rowFields).map(([k, t]) => `${k}: ${scalar[t]}`).join('; ')} };
export type Option = { id: string; title: string; detail?: string };
/** The name of a text. What it says in the person's language comes from the core. */
export type Named = { text: string };
export type FixedOption = { id: string; title: Named; detail?: Named };
/** The texts the app itself asks for. */
export type AppText = ${union(appTexts)};

/** Everything the core can show. */
export type LiveState = {
${d.state.map(s => `  '${s.path}': ${stateType(s.type)};`).join('\n')}
};
export type StateKey = keyof LiveState;
export type Bind = { state: StateKey; not?: boolean };
export type Wording = Bind | Named;

export type ActionName = ${union(d.actions.map(a => a.name))};
export type ActionCall = { do: ActionName; [argument: string]: unknown };

type Base = { id: string; visible?: Bind; grow?: number; yields?: number };
${d.components.map(c => `/** ${c.about} */
export type ${pascal(c.name)}Node = Base & { type: '${c.name}'${c.props.map(p => `; ${p.name}${p.optional || p.fallback !== undefined ? '?' : ''}: ${propType(p)}`).join('')}${c.slots.map(s => `; ${s}: ScreenNode[]`).join('')}${c.children ? '; children: ScreenNode[]' : ''} };`).join('\n')}
export type ScreenNode = ${d.components.map(c => `${pascal(c.name)}Node`).join(' | ')};
export type NodeType = ScreenNode['type'];

export type Screen = {
  id: ScreenId; title: Wording; subtitle?: Wording; titleOpens?: ScreenId; layout: 'fixed' | 'scroll' | 'form'; live: boolean; opensAs: 'tab' | 'page' | 'sheet' | 'halfSheet';
  toolbar: ButtonNode[]; bar: ScreenNode[]; top: ScreenNode[]; body: ScreenNode[];
};
/** A part of the app with tabs of its own, and the button that leads out of it again. */
export type Area = { id: string; leave?: ButtonNode; tabs: { screen: ScreenId; title: Named; icon: IconName }[] };
/** Every screen, as the app came with them. */
export type Pack = { fits: string; app: { start: ScreenId; areas: Area[] }; screens: Screen[] };

/** What a property is when a screen leaves it out. */
export const defaults = ${JSON.stringify(Object.fromEntries(d.components.map(c => [c.name, Object.fromEntries(c.props.filter(p => p.fallback !== undefined).map(p => [p.name, p.fallback]))]).filter(([, v]) => Object.keys(v as object).length)), null, 2)} as const;

/** lucide icon names. */
export const icons: Record<IconName, string> = ${JSON.stringify(Object.fromEntries(Object.entries(d.tokens.icons).map(([k, v]) => [k, v[2]])))};
/** Order matters: drawings from the core name colours by position. */
export const colorNames = ${JSON.stringify(Object.keys(d.tokens.colors))} as const;
export const typeNames = ${JSON.stringify(Object.keys(d.tokens.type))} as const;
`;
}

const kebab = (s: string) => s.replace(/[A-Z]/g, c => '-' + c.toLowerCase());

export function css(d: Design): string {
  const colors = (i: 0 | 1) => Object.entries(d.tokens.colors).map(([k, v]) => `  --${kebab(k)}: ${v[i]};`).join('\n');
  return `/* Generated from design/. Change it there, then run \`npm run generate\`. */
:root {
  color-scheme: light;
${colors(0)}
${Object.entries(d.tokens.space).map(([k, v]) => `  --space-${k}: ${v}px;`).join('\n')}
${Object.entries(d.tokens.radius).map(([k, v]) => `  --radius-${k}: ${v}px;`).join('\n')}
  --touch: ${d.tokens.touch}px;
  --font: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
${Object.entries(d.tokens.type).map(([k, v]) => `  --type-${k}: ${v.weight} ${v.size / 16}rem/${v.fits ? 1 : 1.35} var(--font);`).join('\n')}
}
:root[data-theme='dark'] {
  color-scheme: dark;
${colors(1)}
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme='light']) {
    color-scheme: dark;
${colors(1).replace(/^/gm, '  ')}
  }
}
${Object.entries(d.tokens.type).map(([k, v]) => `.type-${k} { font: var(--type-${k});${v.digits ? ' font-variant-numeric: tabular-nums;' : ''} }`).join('\n')}
${Object.entries(d.tokens.tones).map(([k, v]) => `.tone-${k} { --tone: var(--${kebab(v)}); }`).join('\n')}
`;
}
