// Reads words/, where every text of the app is, and checks the languages against English. words/README.md says how the files are written.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { type Attribute, FluentSerializer, Identifier, Message, type Pattern, Resource, TextElement, Transformer, Visitor, parse } from '@fluent/syntax';

export type Argument = { name: string; type: string; words?: string[]; about: string };
/** A text by the name the code knows it by: `sweep-skipped`, or `curve-blend.about` for an attribute. */
export type Text = { id: string; file: string; pattern: Pattern; args: Argument[]; ownFunction: boolean };
export type Language = { tag: string; name: string; test: boolean; rightToLeft: boolean; texts: Map<string, Text>; missing: string[]; ftl: string };
export type Words = { english: Language; languages: Language[] };

/** The texts that screens name. */
export const SCREENS = 'screens.ftl';
/** The screens and apps show the texts of these files as they are, and look them up by name. */
export const SHOWN = [SCREENS, 'apps.ftl'];
/** The texts of this one are needed where the core isn't, so each app has them in its own way. */
export const DEVICE = 'device.ftl';

const TYPES = ['Key', 'Note', 'Count', 'Number', 'Text', 'Words', 'List', 'Series', 'Day', 'Date', 'Time'];
/** Scripts that run from right to left, and the languages written in them when no script is named. */
const RIGHT_TO_LEFT = /^(ar|arc|ckb|dv|fa|he|iw|khw|ks|ps|sd|syr|ug|ur|yi)\b|-(Arab|Hebr|Thaa|Syrc|Nkoo|Adlm|Rohg)\b/;

/** What the core looks up by name: how the language is called, and its keys. */
const BY_NAME = /^(language-name|key-names|syllable-.+)$/;

/** What KEY can be given: a key, or a note with no octave. */
const KEY = /^[A-G]♯?[0-8]?$/;

/** Every variable a pattern asks for, and the texts it is made of. */
class Uses extends Visitor {
  variables = new Set<string>();
  texts = new Set<string>();
  unknown: string[] = [];
  selects: { variable: string; keys: string[] }[] = [];
  override visitVariableReference(n: any) { this.variables.add(n.id.name); }
  override visitMessageReference(n: any) { this.texts.add(n.attribute ? `${n.id.name}.${n.attribute.name}` : n.id.name); }
  override visitFunctionReference(n: any) {
    const [given] = n.arguments.positional;
    if (n.id.name === 'KEY' ? given?.type !== 'StringLiteral' || !KEY.test(given.value) : n.id.name !== 'NUMBER') this.unknown.push(n.id.name);
    this.genericVisit(n);
  }
  override visitSelectExpression(n: any) {
    if (n.selector.type === 'VariableReference') this.selects.push({ variable: n.selector.id.name, keys: n.variants.filter((v: any) => v.key.type === 'Identifier').map((v: any) => v.key.name) });
    this.genericVisit(n);
  }
}
const usesOf = (p: Pattern) => { const u = new Uses(); u.visit(p); return u; };

export function loadWords(root: string, fail: (where: string, what: string) => void): Words {
  const read = (tag: string) => {
    const texts = new Map<string, Text>();
    const entries: (Message | any)[] = [];
    for (const file of readdirSync(join(root, tag)).filter(f => f.endsWith('.ftl')).sort()) {
      const at = `words/${tag}/${file}`;
      for (const e of parse(readFileSync(join(root, tag, file), 'utf8'), {}).body) {
        if (e.type === 'Junk') { fail(at, `can't be read: ${e.annotations.map(a => a.message).join(', ')}, at "${e.content.trim().split('\n')[0]}"`); continue; }
        if (e.type === 'Term') { entries.push(e); continue; }
        if (e.type !== 'Message') continue;
        entries.push(e);
        const name = e.id.name;
        const comment = e.comment?.content ?? '', args = argumentsOf(at, name, comment);
        const ownFunction = !/^A part of /m.test(comment) && !BY_NAME.test(name);
        const put = (id: string, pattern: Pattern | null) => {
          if (!pattern) return;
          if (texts.has(id)) fail(at, `${id} is there twice`);
          texts.set(id, { id, file, pattern, args, ownFunction });
        };
        put(name, e.value);
        for (const a of e.attributes as Attribute[]) put(`${name}.${a.id.name}`, a.value);
      }
    }
    return { texts, entries };
  };
  const argumentsOf = (at: string, id: string, comment: string): Argument[] => comment.split('\n').flatMap(line => {
    if (!line.startsWith('$')) return [];
    const m = /^\$([a-z][a-z-]*) \((one of ([^)]+)|\w+)\) - (.+)$/.exec(line);
    if (!m) { fail(at, `${id}: can't read "${line}". It should be like: $key (Key) - the key left out`); return []; }
    const words = m[3]?.split(',').map(w => w.trim());
    if (!words && !TYPES.includes(m[2])) fail(at, `${id}: no type ${m[2]}. There are ${TYPES.join(', ')}`);
    return [{ name: m[1], type: words ? 'one of' : m[2], ...(words ? { words } : {}), about: m[4] }];
  });

  const en = read('en');
  /** What a text asks for, itself or through the texts it is made of. */
  const needs = (texts: Map<string, Text>, id: string, seen = new Set<string>()): Set<string> => {
    const t = texts.get(id);
    if (!t || seen.has(id)) return new Set();
    seen.add(id);
    const u = usesOf(t.pattern);
    return new Set([...u.variables, ...[...u.texts].flatMap(x => [...needs(texts, x, seen)])]);
  };
  const check = (tag: string, texts: Map<string, Text>) => {
    for (const t of texts.values()) {
      const at = `words/${tag}/${t.file}`, english = en.texts.get(t.id);
      if (!english) { fail(at, `${t.id} isn't in English, so nothing shows it`); continue; }
      const u = usesOf(t.pattern);
      for (const f of u.unknown) fail(at, `${t.id}: ${f} isn't a function, or can't take that. There are NUMBER($count) and KEY("A4")`);
      for (const x of u.texts) if (!texts.has(x) && !en.texts.has(x)) fail(at, `${t.id} uses ${x}, which isn't there`);
      for (const v of needs(texts, t.id)) if (!english.args.some(a => a.name === v)) fail(at, `${t.id} uses $${v}, which ${tag === 'en' ? 'its comment has to explain' : 'it isn\'t given'}`);
      for (const s of u.selects) {
        const known = english.args.find(a => a.name === s.variable)?.words;
        for (const k of known ? s.keys : []) if (!known!.includes(k)) fail(at, `${t.id}: $${s.variable} is never ${k}`);
      }
    }
  };
  check('en', en.texts);
  for (const t of en.texts.values()) {
    if (t.id.includes('.')) continue; // an attribute need not use all that its text is given
    for (const a of t.args) if (!needs(en.texts, t.id).has(a.name) && !a.about.endsWith('not needed in English')) fail(`words/en/${t.file}`, `${t.id} never uses $${a.name}`);
  }

  for (const t of en.texts.values()) if ([...SHOWN, DEVICE].includes(t.file) && t.args.some(a => a.type !== 'Text')) fail(`words/en/${t.file}`, `${t.id} can only be given Text, since an app fills it in`);

  for (const t of en.texts.values()) if (t.file === 'apps.ftl' && !t.id.startsWith('app-')) fail('words/en/apps.ftl', `${t.id} has to start with app-`);

  const language = (tag: string, texts: Map<string, Text>, entries: any[], test = false): Language => ({
    tag, name: texts.has('language-name') ? flat(texts.get('language-name')!.pattern) : tag, test, texts, rightToLeft: RIGHT_TO_LEFT.test(tag), missing: [...en.texts.keys()].filter(id => !texts.has(id)),
    ftl: new FluentSerializer().serialize(new Resource(entries.filter(e => e.type === 'Term' || en.texts.get(e.id.name)?.file !== DEVICE).map(e => Object.assign(e.clone(), { comment: null })))),
  });
  const languages = [language('en', en.texts, en.entries)];
  for (const d of readdirSync(root, { withFileTypes: true }).filter(d => d.isDirectory() && d.name !== 'en').map(d => d.name).sort()) {
    const { texts, entries } = read(d);
    check(d, texts);
    if (!texts.has('language-name')) fail(`words/${d}`, 'needs language-name');
    languages.push(language(d, texts, entries));
  }
  for (const [tag, change, own] of [
    ['en-XA', longer, { 'language-name': 'Test: long words', 'key-names': 'syllables' }],
    ['ar-XB', turned, { 'language-name': 'Test: right to left', 'key-names': 'german' }],
  ] as const) {
    const entries = en.entries.map(e => pretend(e, change, own));
    const patterns = new Map<string, Pattern>(entries.filter(e => e.type === 'Message').flatMap(e => [[e.id.name, e.value], ...e.attributes.map((a: any) => [`${e.id.name}.${a.id.name}`, a.value])]));
    languages.push(language(tag, new Map([...en.texts].map(([id, t]) => [id, { ...t, pattern: patterns.get(id)! }])), entries, true));
  }
  return { english: languages[0], languages };
}

// ---- languages made up to try the app with, named as Android names its own ----

const ACCENTS: Record<string, string> = Object.fromEntries([...'AaBbCcDdEeFfGgHhIiJjKkLlMmNnOoPpQqRrSsTtUuVvWwXxYyZz'].map((c, i) => [c, [...'ÅåƁƀÇçÐðÉéƑƒĜĝĤĥÎîĴĵĶķĻļṀḿÑñÖöÞþǪǫŔŕŠšŢţÛûṼṽŴŵẊẋÝýŽž'][i]]));
/** Accents, and about a third more length: what German or Finnish does to a layout. The brackets show where a text was cut off or glued. */
const longer = (t: string) => t.replace(/[A-Za-z]/g, c => ACCENTS[c]);
/** Every word written from right to left. */
const turned = (t: string) => t.replace(/[A-Za-z][A-Za-z']*/g, w => `\u200f\u202e${w}\u202c\u200f`);

function pretend(entry: any, change: (t: string) => string, own: Record<string, string>) {
  const e = entry.clone();
  const fixed = e.id && own[e.id.name];
  if (e.id?.name.startsWith('syllable-')) return e; // these are as short in every language
  class Change extends Transformer { override visitTextElement(t: any) { t.value = change(t.value); return t; } }
  const length = (p: any): number => p.elements.reduce((n: number, x: any) => n + (x.type === 'TextElement' ? x.value.length : 6), 0);
  const of = (p: any) => {
    if (fixed) { p.elements = [new TextElement(fixed)]; return; }
    const extra = 'one two three four five six seven eight nine ten eleven twelve'.slice(0, Math.max(1, Math.round(length(p) * 0.35))).trim();
    new Change().visit(p);
    if (change === longer && !p.elements.some((x: any) => x.type === 'TextElement' && x.value.includes('\n'))) p.elements = [new TextElement('['), ...p.elements, new TextElement(` ${extra}]`)];
  };
  if (e.value) of(e.value);
  for (const a of e.attributes ?? []) of(a.value);
  return e;
}

// ---- what the core is compiled from ----

const snake = (s: string) => s.replace(/[-.]/g, '_');
const rustType: Record<string, string> = { Key: 'u8', Note: 'u8', Count: 'usize', Number: 'Number', Text: '&str', Words: 'Say', List: 'Vec<Say>', Series: 'Vec<Say>', Day: 'f64', Date: 'f64', Time: 'f64', 'one of': '&\'static str' };
const rustValue = (a: Argument) => {
  const v = snake(a.name);
  switch (a.type) {
    case 'Words': return v;
    case 'Text': return `Say::Text(${v}.to_owned())`;
    case 'one of': return `Say::Word(one_of(${v}, &[${a.words!.map(w => `"${w}"`).join(', ')}]))`;
    case 'List': return `Say::List(${v})`;
    default: return `Say::${a.type}(${v})`;
  }
};
const quoted = (t: string) => t.split('\n').map(l => `    // ${l}`.trimEnd()).join('\n');

/** One function for each text the core words itself, and the list of those that screens and apps show as they are. */
export function rustWords(w: Words): string {
  const all = [...w.english.texts.values()].filter(t => t.file !== DEVICE);
  const own = all.filter(t => !SHOWN.includes(t.file) && t.ownFunction), shown = all.filter(t => SHOWN.includes(t.file));
  const written = new FluentSerializer();
  const inEnglish = (t: Text) => written.serializeEntry(new Message(new Identifier(snake(t.id)), t.pattern)).trim().replace(/^\w+ =\s*/, '');
  return `// Generated from words/. Change it there, then run \`npm run generate\` in design/.
#![cfg_attr(rustfmt, rustfmt_skip)]
//! Every text the core words, as a function that takes what the text needs.

use super::{Language, Number, Say};
use std::borrow::Cow::Borrowed;

/// Every language there is, English first. Those for tests are only for a device that asks for them.
pub static LANGUAGES: [Language; ${w.languages.length}] = [
${w.languages.map(l => `    Language { tag: Borrowed("${l.tag}"), name: Borrowed("${l.name}"), test: ${l.test}, right_to_left: ${l.rightToLeft}, texts: Borrowed(include_str!("../../words/${l.tag}.ftl")) },`).join('\n')}
];

/// The texts that screens and apps show as they are, with what an app fills in. They get all of them at the start and when the language changes.
pub static SHOWN: [(&str, &[&str]); ${shown.length}] = [
${shown.map(t => `    ("${t.id}", &[${t.args.map(a => `"${a.name}"`).join(', ')}]),`).join('\n')}
];

fn one_of(word: &'static str, words: &[&str]) -> &'static str {
    debug_assert!(words.contains(&word), "{word} isn't one of {words:?}");
    word
}

/// Named as in words/en/, with what each says in English.
pub mod say {
    #![allow(clippy::too_many_arguments)]
    use super::*;
${own.map(t => {
    const args = t.id.includes('.') ? t.args.filter(a => usesOf(t.pattern).variables.has(a.name)) : t.args;
    return `
${quoted(inEnglish(t))}
    pub fn ${snake(t.id)}(${args.map(a => `${snake(a.name)}: ${rustType[a.type]}`).join(', ')}) -> Say {
        Say::Message("${t.id}", vec![${args.map(a => `("${a.name}", ${rustValue(a)})`).join(', ')}])
    }`;
  }).join('\n')}
}
`;
}

/** The texts the device needs without the core, for every language: `{ en: { "web-stopped": "Open Piano Tuner stopped" } }`. */
export const deviceWords = (w: Words, part: string): Record<string, Record<string, string>> => Object.fromEntries(w.languages.map(l => [l.tag, Object.fromEntries(
  [...w.english.texts.values()].filter(t => t.file === DEVICE && t.id.startsWith(part)).map(t => {
    return [t.id, flat((l.texts.get(t.id) ?? t).pattern)];
  }))]));
/** A text that is given nothing. */
const flat = (p: Pattern) => p.elements.map((e: any) => (e.type === 'TextElement' ? e.value : e.expression.value)).join('');

/** The texts app code asks for by name, all but the "app-". */
export const appTexts = (w: Words): string[] => [...w.english.texts.values()].filter(t => t.file === 'apps.ftl').map(t => t.id.replace(/^app-/, ''));
