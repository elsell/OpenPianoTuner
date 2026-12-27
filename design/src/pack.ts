// What can reach an app that is already installed: the screens without `live: true`, and every word. docs/screens.md explains it.
//   npm run pack -- <folder>    adds a signed pack to a folder like the one on the branch `screens`, unless the newest one there says the same.
// It takes the key from SCREENS_SIGNING_KEY, the version of the newest app these screens belong to from VERSION, and what changed since
// that version, for What's new, from OPENPIANOTUNER_NEWS.
import { createHash, createPrivateKey, sign } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { DesignError, load, type Design } from './model.ts';
import { DEVICE, SCREENS, SHOWN, loadWords, type Words } from './words.ts';

/** Goes up when a pack is written another way, so that no app gets one it would misread. */
const FORMAT = 1;
const short = (what: unknown) => createHash('sha256').update(JSON.stringify(what)).digest('hex').slice(0, 16);

/**
 * One word for all that the code of an app knows about its screens and words. An app takes only a pack with the same word as its own, so
 * a pack never names anything the app hasn't got, and never leaves out what one of the app's own live screens counts on.
 */
export const fits = (d: Design, w: Words): string => short([
  FORMAT,
  d.components.map(({ about: _, ...c }) => c), d.drawings, d.state.map(s => [s.path, s.type]), d.actions, d.rowFields,
  Object.keys(d.tokens.icons), Object.keys(d.tokens.tones), Object.keys(d.tokens.space),
  d.app, d.screens.map(s => (s.live ? s : [s.id, s.opensAs])),
  // screens bring the names of their own texts along, while code asks for all others by name
  [...w.english.texts.values()].filter(t => t.file !== DEVICE && t.file !== SCREENS).map(t => [t.id, t.args.map(a => [a.name, a.type, a.words])]),
]);

/** The part of a pack that a change of the design changes. */
export const content = (d: Design, w: Words) => ({
  screens: d.screens.filter(s => !s.live),
  languages: w.languages.filter(l => !l.test).map(l => ({ tag: l.tag, name: l.name, rightToLeft: l.rightToLeft, texts: l.ftl })),
  shown: [...w.english.texts.values()].filter(t => SHOWN.includes(t.file)).map(t => [t.id, t.args.map(a => a.name)]),
});
/** Tells whether two packs, or a pack and what an app came with, hold the same. */
export const hash = (d: Design, w: Words): string => short(content(d, w));

function add(folder: string) {
  const { SCREENS_SIGNING_KEY: key, VERSION: from, OPENPIANOTUNER_NEWS: news = '' } = process.env;
  if (!key || !from) throw new DesignError('SCREENS_SIGNING_KEY and VERSION have to be set.');
  const design = resolve(dirname(fileURLToPath(import.meta.url)), '..');
  const wrong: string[] = [];
  const words = loadWords(join(design, '../words'), (where, what) => { wrong.push(`${where}: ${what}`); });
  if (wrong.length) throw new DesignError(wrong.join('\n'));
  const d = load(design, words), own = fits(d, words), same = hash(d, words);
  const here = join(folder, own), newest = join(here, 'newest');
  const [last, is] = existsSync(newest) ? readFileSync(newest, 'utf8').trim().split(' ') : ['0', ''];
  if (is === same) return console.log(`Nothing new for ${own}.`);
  // seconds since 1970, so that a later pack always has the higher number, also when it takes a change back
  const number = Math.max(Math.floor(Date.now() / 1000), Number(last) + 1);
  const body = JSON.stringify({ fits: own, from, number, hash: same, news, ...content(d, words) });
  const signature = sign(null, Buffer.from(body), createPrivateKey(key)).toString('hex');
  mkdirSync(here, { recursive: true });
  writeFileSync(join(here, `${number}.json`), `${signature}\n${body}`);
  writeFileSync(newest, `${number} ${same}\n`);
  console.log(`Pack ${number} for ${own}, ${Math.round(body.length / 1024)} KB.`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try { add(process.argv[2] ?? '.'); } catch (e) {
    if (!(e instanceof DesignError)) throw e;
    console.error(e.message); process.exit(1);
  }
}
