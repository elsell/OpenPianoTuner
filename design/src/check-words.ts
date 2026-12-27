// Looks for words written in code. All text is in words/, so that it can be translated.
// A line that has to keep its words says why, in it or just above: `words-ok: file names are the same in every language`.
// `words-ok below: the reason` counts until the function, or whatever else starts at the margin, ends.
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
type Kind = 'rust' | 'swift' | 'kotlin' | 'ts';
const places: { folder: string; kind: Kind; ends: string; not?: RegExp }[] = [
  { folder: 'core/crates/app/src', kind: 'rust', ends: '.rs', not: /generated\.rs$/ },
  { folder: 'core/crates/tuning/src', kind: 'rust', ends: '.rs' },
  { folder: 'apps/ios/OpenPianoTuner', kind: 'swift', ends: '.swift', not: /^Generated/ },
  { folder: 'apps/android/app/src/main/java', kind: 'kotlin', ends: '.kt', not: /generated/ },
  { folder: 'apps/web/src', kind: 'ts', ends: '.ts', not: /^(generated|wasm)/ },
  { folder: 'apps/web/src', kind: 'ts', ends: '.vue' },
];

/** What is only for whoever works on the app. */
const forUs = /\b(console\.\w+|panic!|unreachable!|expect|Error|error|fatalError|assertionFailure|deprecated|Suppress|Log\.\w+(\.\w+)*|e?println!|unimplemented!)\s*\(\s*$|\b(Log\.\w+|(debug_)?assert\w*!)\([^)]*$|\b(closest|querySelector(All)?)\($|\bkey === $/;
/** Two words in a row, or one written like a title. What goes into a text while the app runs doesn't count. */
const isText = (s: string) => {
  const said = s.replace(/\\\([^)]*\)|\$\{[^}]*\}|\$\w+|\{[^}]*\}|\\[nt]/g, ' • ');
  if (/^\([a-z-]+: [a-z-]+\)$/.test(s)) return false; // asks a browser about its window
  return /\p{L}{2,}[,.:;]? \p{L}+/u.test(said) || /^\s*\p{Lu}\p{Ll}+[.!?…]?\s*$/u.test(said);
};

/** Every string in this code, with the line it starts on and the code just before it. Comments are skipped. */
function strings(code: string, kind: Kind): { text: string; at: number; before: string }[] {
  const found: { text: string; at: number; before: string }[] = [];
  const quotes = kind === 'ts' ? /['"`]/ : /"/;
  let line = 1, from = 0;
  const pass = (to: number) => { for (; from < to; from++) if (code[from] === '\n') line++; };
  for (let i = 0; i < code.length; i++) {
    const c = code[i]!;
    if (code.startsWith('//', i)) i = (code.indexOf('\n', i) + code.length + 1) % (code.length + 1) - 1;
    else if (code.startsWith('/*', i)) i = code.indexOf('*/', i) + 1;
    // a character, or in Rust the name of a lifetime
    else if (kind !== 'ts' && c === "'") i += /^'(\\u?\{?[^']*|[^'\\])'/.exec(code.slice(i, i + 14))?.[0].length ?? 1, i--;
    // a pattern
    else if (kind === 'ts' && c === '/' && /[(,=:[!&|?{};\n]\s*$/.test(code.slice(Math.max(0, i - 20), i))) i += /^\/(\\.|\[(\\.|[^\]])*\]|[^/\\\n])+\//.exec(code.slice(i))?.[0].length ?? 1, i--;
    else if (quotes.test(c)) {
      const end = code.startsWith('"""', i) ? '"""' : c, raw = /r#*$/.exec(code.slice(Math.max(0, i - 3), i))?.[0];
      const start = i + end.length;
      let j = start;
      if (kind === 'rust' && raw) j = code.indexOf(`"${raw.slice(1)}`, start);
      else for (; j < code.length && !code.startsWith(end, j); j++) {
        if (code[j] === '\\' && code[j + 1] === '(') { for (let deep = 0; ; j++) { if (code[j] === '(') deep++; if (code[j] === ')' && !--deep) break; } }
        else if (code[j] === '\\') j++;
        else if (code[j] === '$' && code[j + 1] === '{') { for (let deep = 0; ; j++) { if (code[j] === '{') deep++; if (code[j] === '}' && !--deep) break; } }
      }
      pass(i);
      found.push({ text: code.slice(start, j), at: line, before: code.slice(Math.max(0, i - 60), i) });
      i = j + end.length - 1;
    }
  }
  return found;
}

let wrong = 0;
for (const { folder, kind, ends, not } of places) for (const file of readdirSync(join(root, folder), { recursive: true, encoding: 'utf8' })) {
  if (!file.endsWith(ends) || not?.test(file)) continue;
  let code = readFileSync(join(root, folder, file), 'utf8');
  const lines = code.split('\n');
  let open = false;
  const kept = lines.map(l => {
    const was = open;
    if (l.includes('words-ok below: ')) open = true;
    else if (/^[})\]]/.test(l)) open = false;
    return was || open;
  });
  const say = (at: number, what: string) => {
    if (kept[at - 1] || [lines[at - 1], lines[at - 2]].some(l => l?.includes('words-ok: '))) return;
    console.error(`${folder}/${file}:${at} has words in it: ${what.trim()}`);
    wrong++;
  };
  if (ends === '.vue') {
    const blank = (s: string) => s.replace(/[^\n]/g, ' ');
    code = code.replace(/<style[\s\S]*?<\/style>/g, blank);
    const shown = /<template>[\s\S]*<\/template>/.exec(code);
    if (shown) {
      const start = code.slice(0, shown.index).split('\n').length;
      // Words between tags, and in attributes that are read aloud or shown.
      const bare = shown[0].replace(/\{\{[\s\S]*?\}\}/g, blank);
      const outside = bare.replace(/<!--[\s\S]*?-->/g, blank).replace(/<\/?[a-zA-Z](?:"[^"]*"|[^>"])*>/g, blank);
      outside.split('\n').forEach((l, i) => { if (/\p{L}{2}/u.test(l)) say(start + i, l); });
      bare.split('\n').forEach((l, i) => { for (const m of l.matchAll(/\s(?:title|alt|placeholder|aria-(?:label|description|valuetext|roledescription))="([^"]*\p{L}[^"]*)"/gu)) say(start + i, m[1]!); });
      code = code.replace(shown[0], s => s.replace(/"[^"]*"/g, a => a.replace(/^"|"$/g, ' ')).replace(/<[a-zA-Z/!-]+|>/g, blank)); // what is left of a tag is code
    }
  }
  // Tests stand at the end of a file.
  if (kind === 'rust') code = code.replace(/#\[cfg\(test\)\][\s\S]*$/, '');
  for (const s of strings(code, kind)) if (isText(s.text) && !forUs.test(s.before)) say(s.at, s.text);
}
if (wrong) {
  console.error(`\nWords belong in words/, where they can be translated. words/README.md says how.`);
  process.exit(1);
}
