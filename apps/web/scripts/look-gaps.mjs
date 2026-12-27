// Only for this branch's pictures.
import { createServer } from 'node:http';
import { mkdirSync, readFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
const out = process.argv[2]; mkdirSync(out, { recursive: true });
const dist = resolve(fileURLToPath(new URL('../dist', import.meta.url)));
const kinds = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml' };
const server = createServer((q, r) => { try { const p = join(dist, new URL(q.url, 'http://x').pathname.replace(/\/$/, '/index.html')); const f = readFileSync(p); r.writeHead(200, { 'content-type': kinds[extname(p)] ?? 'application/octet-stream' }).end(f); } catch { r.writeHead(404).end(); } });
await new Promise(d => server.listen(0, '127.0.0.1', d));
const home = `http://localhost:${server.address().port}/`;
const browser = await chromium.launch({ args: ['--force-device-scale-factor=2'] });
const sample = readFileSync(new URL('../../../review/sample-piano.json', import.meta.url), 'utf8');
const problems = [];
async function fill(page) {
  await page.goto(`${home}nothing-here`);
  await page.evaluate(records => new Promise((ok, no) => { const r = indexedDB.open('opentuner', 1); r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' }); r.onerror = () => no(r.error); r.onsuccess = () => { const t = r.result.transaction('records', 'readwrite'); for (const { key, text } of JSON.parse(records)) t.objectStore('records').put({ key, text, blob: new Uint8Array() }); t.oncomplete = () => { r.result.close(); ok(); }; }; }), sample);
}
const cut = () => [...document.querySelectorAll('button, p, h1, h2, dt, dd, label, .title')].filter(e => e.getBoundingClientRect().width && !e.closest('.unseen, .graph-names, [inert]') && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline').map(e => e.textContent.trim().slice(0, 50)).concat(document.querySelector('main .screen > .body[data-over]') ? ['HAS TO SCROLL'] : []);
async function part(width, height, scheme) {
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, colorScheme: scheme, locale: 'en-US', acceptDownloads: true });
  const page = await context.newPage(); const size = `${width}-${scheme}`;
  page.on('pageerror', e => problems.push(`${size}: ${e.message}`));
  const go = async h => { await page.evaluate(h => { location.hash = h; }, h); await page.waitForTimeout(450); };
  const take = async n => { for (const c of await page.evaluate(cut)) problems.push(`${size} ${n}: ${c}`); await page.screenshot({ path: join(out, `${n}-${size}.png`) }); };
  const strike = async (tab, key, off, wait = 2400) => { await go(`${tab}/testPiano`); await page.locator('dialog[open] select').first().selectOption(String(key)); const s = page.locator('dialog[open] input[type=range]'); await s.nth(0).fill(String(off)); await s.nth(1).fill('0'); await page.getByRole('button', { name: 'Strike', exact: true }).click(); await go(tab); await page.waitForTimeout(wait); };
  await page.goto(home); await page.waitForSelector('main .screen'); await page.waitForTimeout(500);
  await take('1-gate');
  await go('#/tune/newPiano'); await page.locator('dialog input').first().fill('Church hall'); await page.waitForTimeout(200); await take('2-new-piano');
  await fill(page); await page.goto(`${home}#/tune`); await page.waitForSelector('main .screen'); await page.waitForTimeout(600);
  await strike('#/tune', 49, 0); await take('3-check-offered');
  await strike('#/tune', 52, 6); await take('4-slow-key');
  await go('#/check'); await take('5-check');
  await go('#/check/checks'); await take('6-saved-checks');
  await go('#/tune/news'); await take('7-news');
  await go('#/tune/piano'); await take('8-piano');
  if (width === 390) {
    await go('#/client/testPiano'); await page.locator('main .tools button').first().dispatchEvent('click'); await page.waitForTimeout(700);
    const strikes = page.locator('dialog button', { hasText: /^Strike$/ }).first();
    for (let i = 0; i < 9; i++) { await strikes.dispatchEvent('click'); await page.waitForTimeout(3600); }
    await take('9-self-check');
    const [file] = await Promise.all([page.waitForEvent('download', { timeout: 10000 }), page.getByRole('button', { name: 'Send it to your tuner' }).click()]);
    const at = join(out, 'check.json'); await file.saveAs(at); console.log('sent', file.suggestedFilename());
    const other = await (await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, colorScheme: scheme, locale: 'en-US' })).newPage();
    await other.goto(`${home}#/tune/piano`); await other.waitForTimeout(900);
    const [chooser] = await Promise.all([other.waitForEvent('filechooser'), other.getByRole('button', { name: "Open a client's self-check" }).click()]);
    await chooser.setFiles(at); await other.waitForTimeout(1500); await other.screenshot({ path: join(out, `10-opened-${size}.png`) }); console.log('opened at', await other.evaluate(() => location.hash));
  }
  await context.close();
}
for (const r of await Promise.allSettled([part(390, 844, 'light'), part(390, 844, 'dark'), part(1180, 820, 'light'), part(820, 1180, 'light')])) if (r.reason) problems.push(`stopped early: ${r.reason.message}`);
await browser.close(); server.close();
console.log(problems.join('\n') || 'nothing cut off');
