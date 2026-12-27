// Writes what the apps and the core are compiled from. `--check` writes nothing and fails if anything is out of date.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { load, DesignError, type Design } from './model.ts';
import { swift, swiftTokens } from './swift.ts';
import { kotlin, kotlinTokens } from './kotlin.ts';
import { typescript, css } from './web.ts';
import { rust } from './rust.ts';
import { appTexts, deviceWords, loadWords, rustWords } from './words.ts';

const design = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const root = resolve(design, '..');

const wrong: string[] = [];
const words = loadWords(join(root, 'words'), (where, what) => { wrong.push(`${where}: ${what}`); });
if (wrong.length) { console.error(wrong.join('\n')); process.exit(1); }
let d: Design;
try { d = load(design, words); } catch (e) {
  if (!(e instanceof DesignError)) throw e;
  console.error(e.message); process.exit(1);
}

const screens = JSON.stringify(d.screens);
const pack = JSON.stringify({ format: 1, level: d.level, number: 0, hash: createHash('sha256').update(screens).digest('hex').slice(0, 12), app: d.app, screens: d.screens });

const files: Record<string, string> = {
  'apps/web/src/generated/contract.ts': typescript(d, appTexts(words)),
  'apps/web/src/generated/tokens.css': css(d),
  'apps/web/src/generated/screens.json': pack,
  'apps/ios/OpenTuner/Generated/Contract.swift': swift(d, appTexts(words)),
  'apps/ios/OpenTuner/Generated/Tokens.swift': swiftTokens(d),
  'apps/ios/OpenTuner/Resources/screens.json': pack,
  'apps/android/app/src/main/java/org/opentuner/app/generated/Contract.kt': kotlin(d, appTexts(words)),
  'apps/android/app/src/main/java/org/opentuner/app/generated/Tokens.kt': kotlinTokens(d),
  'apps/android/app/src/main/assets/screens.json': pack,
  'apps/web/src/generated/words.json': JSON.stringify(deviceWords(words, 'web-')),
  'core/crates/app/src/generated.rs': rust(d),
  'core/crates/app/src/words/generated.rs': rustWords(words),
  ...Object.fromEntries(words.languages.map(l => [`core/crates/app/words/${l.tag}.ftl`, l.ftl])),
};

const check = process.argv.includes('--check');
let stale = 0;
for (const [name, text] of Object.entries(files)) {
  const path = join(root, name), body = text.endsWith('\n') || name.endsWith('.json') ? text : text + '\n';
  if (existsSync(path) && readFileSync(path, 'utf8') === body) continue;
  if (check) { console.error(`${name} is out of date`); stale++; continue; }
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, body);
  console.log(`wrote ${name}`);
}
if (stale) { console.error('Run `npm run generate` in design/ and commit the result.'); process.exit(1); }
