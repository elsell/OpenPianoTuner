// broken.mjs <kind> <folder> : adds a newer pack that is torn, or signed but not drawable, to a folder of packs
import { createPrivateKey, sign } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
const [kind, folder] = process.argv.slice(2);
const fits = readdirSync(folder).find(f => /^[0-9a-f]{16}$/.test(f)), here = `${folder}/${fits}`;
const [last] = readFileSync(`${here}/newest`, 'utf8').split(' ');
const number = Number(last) + 1;
const good = readdirSync(here).filter(f => f.endsWith('.json')).sort()[0];
const body = JSON.parse(readFileSync(`${here}/${good}`, 'utf8').split('\n')[1]);
body.number = number; body.hash = kind;
if (kind === 'undrawable') body.screens.find(s => s.id === 'settings').body.unshift({ id: 'settings.x', type: 'carousel', items: 3 });
let text = JSON.stringify(body);
let signature = sign(null, Buffer.from(text), createPrivateKey(process.env.SCREENS_SIGNING_KEY)).toString('hex');
if (kind === 'torn') text = text.replace('Changed without a new version', 'Changed by someone else entirely');
writeFileSync(`${here}/${number}.json`, `${signature}\n${text}`);
writeFileSync(`${here}/newest`, `${number} ${kind}\n`);
console.log(kind, number);
