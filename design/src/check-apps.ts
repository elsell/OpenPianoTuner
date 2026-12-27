// Looks for colours and sizes written by hand in app code. They belong in tokens.yaml, where all three apps get them.
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const rules: { folder: string; ends: string[]; not: RegExp; bad: [RegExp, string][] }[] = [
  { folder: 'apps/web/src', ends: ['.vue', '.ts', '.css'], not: /generated/, bad: [[/#[0-9a-fA-F]{6}\b|\brgba?\(|\bhsla?\(/, 'a colour'], [/screen(Id|\.id)?\s*===?\s*'/, 'code for one screen']] },
  { folder: 'apps/ios/OpenPianoTuner', ends: ['.swift'], not: /Generated/, bad: [[/Color\((red|hue|white|hex|\.sRGB)|UIColor\((red|hue|white)|Color\.(red|blue|green|orange|gray|black|white|yellow|purple|pink)\b/, 'a colour'], [/screen\.id\s*==\s*\./, 'code for one screen']] },
  { folder: 'apps/android/app/src/main/java', ends: ['.kt'], not: /generated/, bad: [[/Color\(0x|Color\.(Red|Blue|Green|Gray|Black|White|Yellow|Magenta|Cyan)\b/, 'a colour'], [/\bid\s*==\s*ScreenId\./, 'code for one screen']] },
];
let found = 0;
for (const r of rules) for (const f of readdirSync(join(root, r.folder), { recursive: true, encoding: 'utf8' })) {
  if (r.not.test(f) || !r.ends.some(e => f.endsWith(e))) continue;
  readFileSync(join(root, r.folder, f), 'utf8').split('\n').forEach((line, i) => {
    if (line.includes('design-ok:')) return; // with the reason after the colon
    for (const [re, what] of r.bad) if (re.test(line)) { console.error(`${r.folder}/${f}:${i + 1} writes ${what}: ${line.trim()}`); found++; }
  });
}
if (found) process.exit(1);
