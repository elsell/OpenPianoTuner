// Reads the design files, checks them against each other, and returns one plain description that every generator uses.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { parse } from 'yaml';
import { SCREENS, type Words } from './words.ts';

export type Scalar = 'text' | 'bool' | 'int' | 'number' | 'tone' | 'icon';
export type StateType = Scalar | 'rows' | 'options';
export type Prop = {
  name: string;
  kind: Scalar | 'words' | 'space' | 'action' | 'options' | 'screen' | 'drawing' | 'rows';
  words?: string[];
  type?: string; // the enum's name when kind is words
  code?: boolean; // text only code reads, never shown
  bound: boolean; // must be live state
  bindable: boolean; // may be live state
  optional: boolean;
  fallback?: unknown;
};
export type Component = { name: string; about: string; live: boolean; children: boolean; slots: string[]; props: Prop[] };
export type StateKey = { path: string; group: string; field: string; type: StateType; sample: unknown };
export type ActionDef = { name: string; args: { name: string; type: string }[] };
export type Bind = { state: string; not?: boolean };
export type Node = { id: string; type: string; visible?: Bind; grow?: number; yields?: number; [prop: string]: unknown };
export type Screen = {
  id: string; title: unknown; subtitle?: unknown; titleOpens?: string; layout: 'fixed' | 'scroll' | 'form'; live: boolean;
  opensAs: 'tab' | 'page' | 'sheet' | 'halfSheet'; toolbar: Node[]; bar: Node[]; top: Node[]; body: Node[];
};
/** A part of the app with tabs of its own, and the button that leads out of it again. */
export type Area = { id: string; leave?: Node; tabs: { screen: string; title: { text: string }; icon: string }[] };
export type Tokens = {
  colors: Record<string, [string, string]>; tones: Record<string, string>; space: Record<string, number>; radius: Record<string, number>; touch: number;
  type: Record<string, { size: number; weight: number; ios: string; android: string; digits?: boolean; fits?: boolean }>;
  icons: Record<string, [string, string, string]>;
};
export type Design = {
  tokens: Tokens; components: Component[]; drawings: string[]; state: StateKey[]; actions: ActionDef[]; screens: Screen[];
  app: { start: string; areas: Area[] };
  rowFields: Record<string, string>;
};

const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
export const pascal = (s: string) => s.split(/[._-]/).map(cap).join('');
export const camel = (s: string) => { const p = pascal(s); return p[0].toLowerCase() + p.slice(1); };

export class DesignError extends Error {}

/** `words` is what words/ holds, since a screen names its texts and never writes them. */
export function load(root: string, words: Words): Design {
  const read = (f: string) => parse(readFileSync(join(root, f), 'utf8'));
  const tokens = read('tokens.yaml') as Tokens;
  const cat = read('catalogue.yaml');
  const errors: string[] = [];
  const fail = (where: string, what: string) => { errors.push(`${where}: ${what}`); };

  const usedTexts = new Set<string>();
  /** A fixed text of a screen: the name of one in words/en/screens.ftl. */
  const textOf = (where: string, v: unknown): { text: unknown } => {
    const text = typeof v === 'string' ? words.english.texts.get(v) : undefined;
    if (!text) fail(where, `${JSON.stringify(v)} isn't a text. Give it a name in words/en/${SCREENS} and use that here`);
    else if (text.file !== SCREENS) fail(where, `${v} is in words/en/${text.file}, and the texts of screens are in ${SCREENS}`);
    else usedTexts.add(text.id);
    return { text: v };
  };

  const components: Component[] = Object.entries<any>(cat.components).map(([name, c]) => ({
    name, about: c.about, live: !!c.live, children: !!c.children, slots: c.slots ?? [],
    props: Object.entries<string>(c.props ?? {}).map(([prop, text]) => parseProp(name, prop, text)),
  }));
  const byName = new Map(components.map(c => [c.name, c]));

  const state: StateKey[] = [];
  const st = read('state.yaml');
  for (const [group, fields] of Object.entries<any>(st.state)) for (const [raw, value] of Object.entries<any>(fields)) {
    // YAML reads `name: text = "A"` as one string, and row lists as a map with type and sample.
    if (typeof value === 'string') {
      const m = /^(\w+) = ([\s\S]*)$/.exec(value);
      if (!m) { fail(`state ${group}.${raw}`, `can't read "${value}"`); continue; }
      const type = m[1] as StateType;
      state.push({ path: `${group}.${raw}`, group, field: raw, type, sample: sampleOf(type, m[2]) });
    } else state.push({ path: `${group}.${raw}`, group, field: raw, type: value.type, sample: value.sample });
  }
  const stateBy = new Map(state.map(s => [s.path, s]));
  const rowFields = st.rows.Row as Record<string, string>;

  const actions: ActionDef[] = Object.entries<any>(read('actions.yaml')).map(([name, args]) => ({ name, args: Object.entries<string>(args ?? {}).map(([n, type]) => ({ name: n, type })) }));
  const actionBy = new Map(actions.map(a => [a.name, a]));

  const files = readdirSync(join(root, 'screens')).filter(f => f.endsWith('.yaml') && f !== 'app.yaml').sort();
  const ids = new Set(files.map(f => f.replace('.yaml', '')));
  const app = read('screens/app.yaml');
  const areas = Object.entries<any>(app.areas), tabs = new Set<string>();
  for (const [area, a] of areas) for (const t of a.tabs) {
    if (!ids.has(t.screen)) fail('app.yaml', `no screen ${t.screen}`);
    if (!tokens.icons[t.icon]) fail('app.yaml', `no icon ${t.icon}`);
    if (tabs.has(t.screen)) fail(`app.yaml ${area}`, `${t.screen} is a tab already`);
    tabs.add(t.screen);
    t.title = textOf('app.yaml', t.title);
  }
  if (!tabs.has(app.start)) fail('app.yaml', `the start, ${app.start}, isn't a tab`);

  const bindOf = (where: string, v: unknown, want: StateType[]): Bind | undefined => {
    if (typeof v !== 'string') return undefined;
    const m = /^(!?)\$([a-zA-Z0-9]+\.[a-zA-Z0-9]+)$/.exec(v);
    if (!m) return undefined;
    const key = stateBy.get(m[2]);
    if (!key) { fail(where, `no live state called ${m[2]}`); return { state: m[2] }; }
    if (!want.includes(key.type)) fail(where, `${m[2]} is ${key.type}, needs ${want.join(' or ')}`);
    return m[1] ? { state: m[2], not: true } : { state: m[2] };
  };

  /** Reads what belongs to one screen. */
  const reader = (id: string, live: boolean) => {
    let count = 0;

    const value = (where: string, p: Prop, v: unknown): unknown => {
      if (p.kind === 'action') return action(where, v);
      if (p.kind === 'rows') return bindOf(where, v, ['rows']) ?? (fail(where, 'must be bound to rows'), v);
      if (p.kind === 'options') {
        const b = bindOf(where, v, ['options']); if (b) return b;
        if (!Array.isArray(v)) { fail(where, 'needs a list of options'); return v; }
        return v.map(o => { if (typeof o.id !== 'string') fail(where, `option ${JSON.stringify(o)} needs an id`); return { id: o.id, title: textOf(where, o.title), ...(o.detail ? { detail: textOf(where, o.detail) } : {}) }; });
      }
      if (p.kind === 'screen') { if (!ids.has(v as string)) fail(where, `no screen ${v}`); return v; }
      if (p.kind === 'drawing') { if (!cat.drawings.includes(v)) fail(where, `no drawing ${v}`); return v; }
      if (p.kind === 'space') { if (!(String(v) in tokens.space)) fail(where, `no space ${v}`); return v; }
      if (p.kind === 'words') { if (!p.words!.includes(String(v))) fail(where, `"${v}" isn't one of ${p.words!.join(', ')}`); return v; }
      if (p.code) { if (typeof v !== 'string') fail(where, `${JSON.stringify(v)} isn't a word`); return v; }
      const b = bindOf(where, v, p.kind === 'number' ? ['number', 'int'] : [p.kind]);
      if (b) return b;
      if (p.bound) fail(where, 'must be bound to live state');
      if (p.kind === 'text') return textOf(where, v);
      if (p.kind === 'bool' && typeof v !== 'boolean') fail(where, `${v} isn't true or false`);
      if ((p.kind === 'number' || p.kind === 'int') && typeof v !== 'number') fail(where, `${v} isn't a number`);
      if (p.kind === 'tone' && !(String(v) in tokens.tones)) fail(where, `no tone ${v}`);
      if (p.kind === 'icon' && !tokens.icons[String(v)]) fail(where, `no icon ${v}`);
      return v;
    };

    const action = (where: string, v: any): unknown => {
      const def = actionBy.get(v?.do);
      if (!def) { fail(where, `no action ${v?.do}`); return v; }
      const out: Record<string, unknown> = { do: def.name };
      for (const [k, x] of Object.entries(v)) {
        if (k === 'do') continue;
        const a = def.args.find(q => q.name === k);
        if (!a) fail(where, `${def.name} has no ${k}`);
        else if (a.type === 'screen' && !ids.has(x as string)) fail(where, `no screen ${x}`);
        out[k] = x;
      }
      return out;
    };

    const node = (where: string, raw: any): Node => {
      const keys = Object.keys(raw);
      if (keys.length !== 1) { fail(where, `one component at a time, not ${keys.join(', ')}`); return { id: '?', type: '?' }; }
      const type = keys[0], c = byName.get(type), src = raw[type] ?? {};
      const at = `${where} > ${type}`;
      if (!c) { fail(where, `no component ${type}`); return { id: '?', type }; }
      if (c.live && !live) fail(at, 'only a live screen can hold this');
      const out: Node = { id: src.id ?? `${id}.${++count}`, type };
      if (src.visible !== undefined) { const b = bindOf(at, src.visible, ['bool']); if (b) out.visible = b; else fail(at, 'visible must be live state'); }
      if (src.grow !== undefined) out.grow = src.grow;
      if (src.yields !== undefined) out.yields = src.yields;
      for (const p of c.props) {
        if (src[p.name] === undefined) { if (!p.optional && p.fallback === undefined) fail(at, `needs ${p.name}`); continue; }
        out[p.name] = value(`${at}.${p.name}`, p, src[p.name]);
      }
      const known = new Set(['id', 'visible', 'grow', 'yields', ...c.props.map(p => p.name), ...c.slots, ...(c.children ? ['children'] : [])]);
      for (const k of Object.keys(src)) if (!known.has(k)) fail(at, `has no ${k}`);
      for (const s of c.slots) out[s] = (src[s] ?? []).map((n: any) => node(at, n));
      if (c.children) out.children = (src.children ?? []).map((n: any) => node(at, n));
      return out;
    };

    return { value, node };
  };

  const screens: Screen[] = files.map(file => {
    const id = file.replace('.yaml', '');
    const src = read(`screens/${file}`);
    const live = !!src.live;
    const { value, node } = reader(id, live);

    const title = (k: string) => value(`${id}.${k}`, { name: k, kind: 'text', bound: false, bindable: true, optional: true }, src[k]);
    const known = ['title', 'subtitle', 'titleOpens', 'layout', 'live', 'opensAs', 'toolbar', 'bar', 'top', 'body'];
    for (const k of Object.keys(src)) if (!known.includes(k)) fail(id, `a screen has no ${k}`);
    if (src.titleOpens && !ids.has(src.titleOpens)) fail(id, `no screen ${src.titleOpens}`);
    if (!['fixed', 'scroll', 'form'].includes(src.layout)) fail(id, 'layout must be fixed, scroll or form');
    if (src.opensAs && !['page', 'sheet', 'halfSheet'].includes(src.opensAs)) fail(id, 'opensAs must be page, sheet or halfSheet');
    if (src.opensAs && tabs.has(id)) fail(id, 'is a tab, so it opens as nothing else');
    if (src.top && src.layout === 'fixed') fail(id, 'nothing scrolls under the top of a fixed screen');
    return {
      id, title: title('title'), ...(src.subtitle ? { subtitle: title('subtitle') } : {}), ...(src.titleOpens ? { titleOpens: src.titleOpens } : {}),
      layout: src.layout, live, opensAs: tabs.has(id) ? 'tab' : (src.opensAs ?? 'sheet'),
      toolbar: (src.toolbar ?? []).map((b: any) => node(`${id} toolbar`, { button: b })),
      bar: (src.bar ?? []).map((b: any) => node(`${id} bar`, b)),
      top: (src.top ?? []).map((b: any) => node(`${id} top`, b)),
      body: (src.body ?? []).map((b: any) => node(id, b)),
    } as Screen;
  });

  const map: Design['app'] = {
    start: app.start,
    areas: areas.map(([id, a]) => ({ id, ...(a.leave ? { leave: reader(`app.${id}`, false).node('app.yaml', { button: a.leave }) } : {}), tabs: a.tabs })),
  };

  // Apple's guideline 2.5.19 and plain tidiness: nothing ships that no screen uses.
  const used = new Set<string>(), usedActions = new Set<string>(), usedDrawings = new Set<string>(), usedState = new Set<string>();
  const walk = (x: any): void => {
    if (Array.isArray(x)) return x.forEach(walk);
    if (!x || typeof x !== 'object') return;
    if (typeof x.type === 'string') { used.add(x.type); if (x.type === 'drawing') usedDrawings.add(x.name); }
    if (typeof x.do === 'string') usedActions.add(x.do);
    if (typeof x.state === 'string') usedState.add(x.state);
    Object.values(x).forEach(walk);
  };
  screens.forEach(walk);
  walk(map.areas.map(a => a.leave));
  for (const c of components) if (!used.has(c.name)) fail('catalogue', `no screen uses ${c.name}`);
  for (const d of cat.drawings) if (!usedDrawings.has(d)) fail('catalogue', `no screen uses the drawing ${d}`);
  for (const a of actions) if (!usedActions.has(a.name) && !['app.close', 'app.tab', 'app.answer'].includes(a.name)) fail('actions', `no screen uses ${a.name}`);
  for (const s of state) if (!usedState.has(s.path) && s.path !== 'settings.theme' && s.path !== 'client.presenting') fail('state', `no screen shows ${s.path}`);

  for (const t of words.english.texts.values()) if (t.file === SCREENS && !usedTexts.has(t.id)) fail(`words/en/${t.file}`, `no screen uses ${t.id}`);

  if (errors.length) throw new DesignError(errors.join('\n'));
  return { tokens, components, drawings: cat.drawings, state, actions, screens, app: map, rowFields };

  function parseProp(component: string, name: string, text: string): Prop {
    let s = text.trim(), fallback: unknown;
    const eq = /^(.*?)\s*=\s*(.*)$/.exec(s);
    if (eq) { s = eq[1].trim(); fallback = JSON.parse(/^(true|false|-?[\d.]+)$/.test(eq[2]) ? eq[2] : JSON.stringify(eq[2])); }
    const optional = s.endsWith('?'); if (optional) s = s.slice(0, -1);
    const bound = s.startsWith('bind:'); if (bound) s = s.slice(5);
    if (s.startsWith('[')) return { name, kind: 'words', words: s.slice(1, -1).split(',').map(w => w.trim()), type: pascal(component) + pascal(name), bound: false, bindable: false, optional, fallback };
    if (s === 'code') return { name, kind: 'text', code: true, bound: false, bindable: false, optional, fallback };
    const kind = s as Prop['kind'];
    return { name, kind, bound, bindable: bound || ['text', 'bool', 'number', 'int', 'tone', 'icon'].includes(kind), optional, fallback };
  }
  function sampleOf(type: StateType, text: string): unknown {
    if (type === 'bool') return text === 'true';
    if (type === 'number' || type === 'int') return Number(text);
    return text.startsWith('"') ? JSON.parse(text) : text;
  }
}

// The state of every key, as the previews show it.
