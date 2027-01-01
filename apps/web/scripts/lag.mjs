// Photographs the built app at the sizes that matter, light and dark, and uses it a little on the way.
//   npm run build && npm run look -- /some/folder
// It needs a Chromium that Playwright can open: npx playwright install chromium
import { createServer } from 'node:http';
import { mkdirSync, readFileSync } from 'node:fs';
import { extname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const out = process.argv[2];
if (!out) {
  console.error('Say where the pictures go: npm run look -- /some/folder');
  process.exit(1);
}

/** A server for a tuner who is signed in and in step: it takes everything and has nothing new (core/crates/app/src/sync.rs). */
const account = { '/accounts/token': { access_token: 'made-up', expires_in: 900 }, '/api/v1/libraries': { id: 'made-up' }, '/api/v1/libraries/made-up/changes': { items: [], next: null }, '/api/v1/libraries/made-up/files': { id: 'made-up', content: { state: 'ready' } } };
const signedIn = () => [
  { key: 'sync', text: JSON.stringify({ v: 1, server: new URL(home).host, library: 'made-up', looked: Date.now(), inStep: Date.now() }) },
  { key: 'sign-in', text: JSON.stringify({ pass: 'made-up' }) },
];
const dist = resolve(fileURLToPath(new URL('../dist', import.meta.url)));
const kinds = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.webmanifest': 'application/manifest+json' };
const server = createServer((request, response) => {
  const answer = account[new URL(request.url, 'http://x').pathname];
  if (answer) return void response.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(answer));
  const path = join(dist, new URL(request.url, 'http://x').pathname.replace(/\/$/, '/index.html'));
  try {
    if (!path.startsWith(dist + sep)) throw new Error('outside');
    const file = readFileSync(path);
    response.writeHead(200, { 'content-type': kinds[extname(path)] ?? 'application/octet-stream' }).end(file);
  } catch {
    response.writeHead(200, { 'content-type': 'text/html' }).end('<p>nothing');
  }
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const home = `http://localhost:${server.address().port}/`;


const browser = await chromium.launch({ headless: false, args: ['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream', '--autoplay-policy=no-user-gesture-required'] });
const sample = readFileSync(new URL('../../../review/sample-piano.json', import.meta.url), 'utf8');
/** A made-up piano, already swept and partly tuned, put where the app keeps its records before it starts. */
async function fill(page, more = []) {
  await page.goto(`${home}nothing-here`);
  await page.evaluate(records => new Promise((ok, no) => {
    const r = indexedDB.open('openpianotuner', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' });
    r.onerror = () => no(r.error);
    r.onsuccess = () => {
      const t = r.result.transaction('records', 'readwrite');
      for (const { key, text = '', jpeg = '' } of JSON.parse(records)) t.objectStore('records').put({ key, text, blob: Uint8Array.from(atob(jpeg), c => c.charCodeAt(0)) });
      t.oncomplete = () => { r.result.close(); ok(); };
    };
  }), JSON.stringify([...JSON.parse(sample), ...more]));
}

const context = await browser.newContext({ viewport: { width: 1180, height: 820 } });
const page = await context.newPage(), other = await context.newPage();
await page.bringToFront();
await fill(page);
await page.goto(home);
await page.waitForSelector('main .screen');
const cdp = await context.newCDPSession(page);
await cdp.send('Performance.enable');
const wait = ms => new Promise(ok => setTimeout(ok, ms));
const metrics = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m => [m.name, m.value]));
async function measure(name, strikes) {
  await cdp.send('HeapProfiler.collectGarbage');
  const from = await metrics();
  await page.evaluate(() => { const g = window.gaps = []; let last = performance.now(); const step = now => { if (window.gaps !== g) return; g.push(now - last); last = now; requestAnimationFrame(step); }; requestAnimationFrame(step); });
  for (let i = 0; i < 4; i++) { if (strikes) await page.getByRole('button', { name: 'Strike', exact: true }).click(); await wait(3000); }
  const gaps = (await page.evaluate(() => { const g = window.gaps; window.gaps = null; return g; })).slice(2).sort((a, b) => a - b);
  const to = await metrics(), ms = k => Math.round((to[k] - from[k]) * 1000);
  console.log(`${name.padEnd(36)} frames ${gaps.length}, median ${gaps[gaps.length >> 1].toFixed(1)} ms, 95% ${gaps[Math.floor(gaps.length * .95)].toFixed(1)}, longest ${gaps.at(-1).toFixed(0)}, over 25 ms: ${gaps.filter(g => g > 25).length} | main thread ${ms('TaskDuration')} ms (script ${ms('ScriptDuration')}, layout ${ms('LayoutDuration')}) | heap ${(to.JSHeapUsedSize / 1e6).toFixed(1)} MB, nodes ${to.Nodes}, listeners ${to.JSEventListeners}`);
}
const away = async (ms) => { await other.bringToFront(); await wait(ms); const hidden = await page.evaluate(() => document.hidden); await page.bringToFront(); await wait(ms); return hidden; };
const go = hash => page.evaluate(h => { location.hash = h; }, hash);
await go('#/tune/testPiano'); await wait(1500);
await measure('strikes, before', true);
let hidden; for (let i = 0; i < 20; i++) hidden = await away(700);
console.log('the page was hidden while away:', hidden);
await measure('strikes, after 20 switches', true);
for (let i = 0; i < 6; i++) { await cdp.send('Page.setWebLifecycleState', { state: 'frozen' }); await wait(1500); await cdp.send('Page.setWebLifecycleState', { state: 'active' }); await wait(500); }
await measure('strikes, after 6 freezes', true);
await go('#/tune'); await wait(800);
await page.getByRole('button', { name: 'Listen', exact: true }).first().click(); await wait(2000);
await measure('microphone, before', false);
for (let i = 0; i < 20; i++) await away(700);
await measure('microphone, after 20 switches', false);
for (let i = 0; i < 15; i++) for (const t of ['check', 'tune', 'octave', 'sweep', 'today', 'tune']) { await go(`#/${t}`); await wait(150); }
await wait(1000);
await measure('microphone, after 90 screens', false);
await browser.close(); server.close();
