// Refuses the app's old name, which belongs to another app: once it had no piano in it.
// A line that has to keep it says why, in it or just above: `names-ok: the reason`. What is kept in more places is listed here.
// usage: node tools/names.mjs
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const old = /open[ _.-]?tuner/i;
const kept = [
  { says: /com\.jsksell\.opentuner\.app/g }, // the iPhone app's bundle ID. Apple would take another one for another app
  // Until the server moves to its new sign-in, when all of these change at once:
  { says: /opentuner:\/\/signed-in|android:scheme="opentuner"/g }, // where a sign-in page leads back to; the provider has to know it
  { in: /^core\/crates\/app\/src\/sign_in\.rs$/, says: /CLIENT: &str = "opentuner"/g },
  { in: /^(backend\/|docs\/server\.md$|\.github\/workflows\/server-image\.yml$)/, says: new RegExp(old, 'gi') }, // the names of what runs on the live server
  { in: /^tools\/release\/server\.sh$/, says: /opentuner-migrate-/g }, // a job there
];

process.chdir(fileURLToPath(new URL('..', import.meta.url)));
let wrong = 0;
const say = where => { console.error(where); wrong++; };
for (const file of execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8', maxBuffer: 1 << 26 }).split('\0').filter(Boolean)) {
  const here = kept.filter(k => !k.in || k.in.test(file));
  const clean = text => here.reduce((t, k) => t.replace(k.says, ''), text);
  if (old.test(clean(file))) say(file);
  if (file === 'tools/names.mjs') continue;
  const lines = readFileSync(file, 'utf8').split('\n');
  lines.forEach((line, i) => { if (old.test(line) && old.test(clean(line)) && ![line, lines[i - 1]].some(l => l?.includes('names-ok: '))) say(`${file}:${i + 1}: ${line.trim().slice(0, 160)}`); });
}
if (wrong) {
  console.error(`\nThe app is called Open Piano Tuner, and openpianotuner in code. tools/names.mjs says what may keep its old name.`);
  process.exit(1);
}
