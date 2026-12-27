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

/** The languages people get, without those for tests. */
const spoken = words.languages.filter(l => !l.test).map(l => l.tag);
/** What iPhone asks for, and the text it says then. */
const ASKS = { NSCameraUsageDescription: 'device-camera', NSMicrophoneUsageDescription: 'device-microphone' } as const;
const project = 'apps/ios/OpenTuner.xcodeproj/project.pbxproj';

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
  // What each system reads by itself: which languages there are, and what iPhone says when it asks for the microphone and the camera.
  ...Object.fromEntries(spoken.map(tag => [`apps/ios/OpenTuner/Resources/${tag}.lproj/InfoPlist.strings`, `/* Generated from words/. */\n${Object.entries(ASKS).map(([key, id]) => `${key} = ${JSON.stringify(deviceWords(words, 'device-')[tag]![id])};\n`).join('')}`])),
  [project]: readFileSync(join(root, project), 'utf8')
    .replace(/knownRegions = \([^)]*\)/, `knownRegions = (\n${[...spoken, 'Base'].map(r => `\t\t\t\t${/^\w+$/.test(r) ? r : `"${r}"`},\n`).join('')}\t\t\t)`)
    .replace(/(NS(?:Microphone|Camera)UsageDescription)( = )"[^"]*"/g, (_, key: keyof typeof ASKS, is) => key + is + JSON.stringify(deviceWords(words, 'device-')['en']![ASKS[key]])),
  'apps/android/app/src/main/res/xml/languages.xml': `<?xml version="1.0" encoding="utf-8"?>\n<!-- Generated from words/. -->\n<locale-config xmlns:android="http://schemas.android.com/apk/res/android">\n${spoken.map(l => `    <locale android:name="${l}" />\n`).join('')}</locale-config>\n`,
  'core/crates/app/src/generated.rs': rust(d),
  'core/crates/app/src/words/generated.rs': rustWords(words),
  ...Object.fromEntries(words.languages.map(l => [`core/crates/app/words/${l.tag}.ftl`, l.ftl])),
};

for (const l of words.languages) if (l.missing.length) console.log(`${l.tag} lacks ${l.missing.length} of ${words.english.texts.size} texts, which show in English: ${l.missing.slice(0, 5).join(', ')}${l.missing.length > 5 ? ' ...' : ''}`);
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
