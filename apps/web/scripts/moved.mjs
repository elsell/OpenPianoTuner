// Trial: a browser that has worked with an older version opens the new one. usage: moved.mjs <old dist> <new dist> <folder for pictures>
import { createServer } from 'node:http';
import { readFile, mkdir } from 'node:fs/promises';
import { readFileSync } from 'node:fs';
import { extname, join } from 'node:path';
import { chromium } from 'playwright';
const [older, newer, out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
let site = older, wrong = 0;
const kinds = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.webmanifest': 'application/manifest+json' };
const server = createServer(async (q, a) => {
  const path = new URL(q.url, 'http://x').pathname;
  try { const body = await readFile(join(site, path === '/' ? 'index.html' : path)); a.writeHead(200, { 'content-type': kinds[extname(path)] ?? 'text/html', 'cache-control': 'no-store' }); a.end(body); }
  catch { a.writeHead(404, { 'content-type': 'text/html' }); a.end('nothing'); }
}).listen(8123);
const home = 'http://localhost:8123/';
const check = (what, ok) => { console.log(`${ok ? 'ok   ' : 'WRONG'} ${what}`); if (!ok) wrong++; };
const context = await chromium.launchPersistentContext(join(out, '../profile'), { viewport: { width: 390, height: 844 } });
const page = context.pages()[0] ?? await context.newPage();
page.on('pageerror', e => { console.log('page error', String(e)); wrong++; });
const all = name => page.evaluate(name => new Promise((ok, no) => {
  const r = indexedDB.open(name);
  let none = false;
  r.onupgradeneeded = () => { none = true; r.transaction.abort(); };
  r.onerror = () => (none ? ok(undefined) : no(r.error));
  r.onsuccess = () => {
    const g = r.result.transaction('records').objectStore('records').getAll();
    g.onsuccess = () => { r.result.close(); ok(Object.fromEntries(g.result.map(x => [x.key, `${x.text}|${x.blob.length}|${x.blob.reduce((h, b) => (h * 31 + b) >>> 0, 7)}`]))); };
  };
}), name);
const fill = (name, records) => page.evaluate(([name, records]) => new Promise((ok, no) => {
  const r = indexedDB.open(name, 1);
  r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' });
  r.onerror = () => no(r.error);
  r.onsuccess = () => {
    const t = r.result.transaction('records', 'readwrite');
    for (const { key, text = '', jpeg = '' } of JSON.parse(records)) t.objectStore('records').put({ key, text, blob: Uint8Array.from(atob(jpeg), c => c.charCodeAt(0)) });
    t.oncomplete = () => { r.result.close(); ok(); };
  };
}), [name, JSON.stringify(records)]);
const sample = JSON.parse(readFileSync(new URL('../../../review/sample-piano.json', import.meta.url), 'utf8'));
const noise = Buffer.from(Array.from({ length: 45_000 }, (_, i) => (i * 7919) & 255)).toString('base64');
const many = [...sample, ...Array.from({ length: 700 }, (_, i) => ({ key: `sound/trial${i}`, jpeg: noise }))];
const started = () => page.waitForSelector('main .screen', { timeout: 20_000 }).then(() => true, () => false);
const names = () => page.evaluate(async () => (await indexedDB.databases()).map(d => d.name).sort().join());
const caches = () => page.evaluate(async () => (await window.caches.keys()).join());

await page.goto(`${home}nothing-here`);
await fill('opentuner', many);
await page.goto(`${home}#/clients`);
check('the old version opens', await started());
await page.evaluate(() => navigator.serviceWorker.ready);
await page.waitForTimeout(1500);
console.log('old title:', await page.title(), '| caches:', await caches());
await page.screenshot({ path: `${out}/1-old.png` });
const before = await all('opentuner');
console.log('records:', Object.keys(before).length);

site = newer;
// The way it goes for people: the new version is fetched behind the old one, and is there once every window was closed.
await page.evaluate(async () => { const k = await navigator.serviceWorker.getRegistration(); await k.update(); while (!k.waiting) await new Promise(d => setTimeout(d, 200)); });
await page.goto('about:blank');
await page.waitForTimeout(1500);
const from = Date.now();
await page.goto(`${home}#/clients`);
check('the new version opens', await started());
console.log('took', Date.now() - from, 'ms; title:', await page.title());
await page.waitForTimeout(1500);
await page.screenshot({ path: `${out}/2-new.png` });
const after = await all('openpianotuner') ?? {};
const lost = Object.keys(before).filter(k => !(k in after)), changed = Object.keys(before).filter(k => k in after && after[k] !== before[k]);
check(`nothing is lost (${lost.slice(0, 5)})`, !lost.length);
console.log('changed since:', changed.join(', ') || 'nothing');
check('no client, piano, visit, strike, sound or photo changed', !changed.some(k => /^(client|piano|visit|strike|sound|image|invoice|payment)/.test(k)));
check(`only the new database is left (${await names()})`, await names() === 'openpianotuner');
check(`only the new cache is left (${await caches()})`, /^openpianotuner-\w+$/.test(await caches()));
await page.reload(); await started();
check('and it is all there after another start', Object.keys(before).every(k => k in before) && Object.keys(await all('openpianotuner')).length >= Object.keys(before).length);

// A move that was cut short: half of it is in the new place, the old one is still full.
await page.goto(`${home}nothing-here`);
await page.evaluate(() => new Promise(ok => { const r = indexedDB.deleteDatabase('openpianotuner'); r.onsuccess = ok; r.onblocked = ok; }));
await fill('openpianotuner', many.slice(0, 200));
await fill('opentuner', many);
await page.goto(home); check('after a move that was cut short it opens', await started());
const again = await all('openpianotuner');
check('and all of it is there', many.every(r => r.key in again) && await names() === 'openpianotuner');

// An older version that is still open in another window keeps its pianos until it is told to stop.
await page.goto(`${home}nothing-here`);
await page.evaluate(() => new Promise(ok => { const r = indexedDB.deleteDatabase('openpianotuner'); r.onsuccess = ok; r.onblocked = ok; }));
await fill('opentuner', sample);
const window2 = await context.newPage();
await window2.goto(`${home}nothing-here`);
await window2.evaluate(() => navigator.locks.request('opentuner', () => new Promise(() => {})) && 0);
await page.goto(home);
await page.waitForSelector('.stopped', { timeout: 10_000 });
await page.screenshot({ path: `${out}/3-elsewhere.png` });
check('beside an older window it waits, and moves nothing', Object.keys(await all('opentuner') ?? {}).length === sample.length);
await page.locator('.stopped button').first().click();
check('told to go on, it takes over', await started() && Object.keys(await all('openpianotuner')).length >= sample.length);
await context.close(); server.close();
process.exit(wrong ? 1 : 0);
