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
mkdirSync(out, { recursive: true });

const dist = resolve(fileURLToPath(new URL('../dist', import.meta.url)));
const kinds = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.webmanifest': 'application/manifest+json' };
const server = createServer((request, response) => {
  const path = join(dist, new URL(request.url, 'http://x').pathname.replace(/\/$/, '/index.html'));
  try {
    if (!path.startsWith(dist + sep)) throw new Error('outside');
    const file = readFileSync(path);
    response.writeHead(200, { 'content-type': kinds[extname(path)] ?? 'application/octet-stream' }).end(file);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const home = `http://localhost:${server.address().port}/`;

const sizes = [[360, 640], [390, 844], [844, 390], [820, 1180], [1180, 820], [1440, 900], [1920, 1080]];
const tabs = ['sweep', 'tune', 'check', 'octave', 'client'];
const sheets = ['settings', 'methods', 'piano', 'testPiano', 'recording', 'lastTuning', 'selfCheck', 'moveStrikes', 'news', 'steps'];
/** What a button on a tab turns the screen into, and the button that ends it. */
const modes = [['graphs', 'tune', 'Signal graphs', 'Signal graphs'], ['present', 'client', 'Show the client', 'Done']];
const problems = [];

/** Things a picture can hide: words cut off, controls outside the window, a fixed screen that had to scroll. */
const inspect = () => {
  const found = [];
  const front = document.querySelector('dialog[open] .screen:not([style*="none"])') ?? document.querySelector('main .screen');
  if (front.querySelector(':scope > .body[data-over]')) found.push('has to scroll');
  if (document.documentElement.scrollWidth > innerWidth) found.push('wider than the window');
  for (const e of front.querySelectorAll('button, p, h1, h2, dt, dd, label, .title, .name, .words > *, .pill')) {
    const box = e.getBoundingClientRect();
    if (!box.width || e.closest('.unseen')) continue;
    const words = e.textContent.trim().slice(0, 40);
    if (e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline') found.push(`cut off: ${words}`);
    if (box.left < -1 || box.right > innerWidth + 1) found.push(`outside: ${words}`);
  }
  return [...new Set(found)];
};

// Told only by its contexts, Chromium gives drawings half the dots the words beside them get.
const browser = await chromium.launch({ args: ['--force-device-scale-factor=2'] });
const sample = readFileSync(new URL('../../../review/sample-piano.json', import.meta.url), 'utf8');
/** A made-up piano, already swept and partly tuned, put where the app keeps its records before it starts. */
async function fill(page) {
  await page.goto(`${home}nothing-here`);
  await page.evaluate(records => new Promise((ok, no) => {
    const r = indexedDB.open('opentuner', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' });
    r.onerror = () => no(r.error);
    r.onsuccess = () => {
      const t = r.result.transaction('records', 'readwrite');
      for (const { key, text } of JSON.parse(records)) t.objectStore('records').put({ key, text, blob: new Uint8Array() });
      t.oncomplete = () => { r.result.close(); ok(); };
    };
  }), sample);
}
/** The test piano plays through the same path as the microphone. */
const sounds = { tune: 'Strike', check: 'Strike the check', octave: 'Strike the octave' };

for (const colorScheme of ['light', 'dark']) {
  const context = await browser.newContext({ colorScheme, deviceScaleFactor: 2, serviceWorkers: 'allow' });
  const page = await context.newPage();
  const where = () => { const { width, height } = page.viewportSize(); return `${width}x${height} ${colorScheme} ${new URL(page.url()).hash}`; };
  await fill(page);
  page.on('console', m => ['error', 'warning'].includes(m.type()) && problems.push(`${where()}: ${m.text()}`));
  page.on('pageerror', e => problems.push(`${where()}: ${e.message}`));
  await page.goto(home);
  const take = async name => {
    for (const p of await page.evaluate(inspect)) problems.push(`${where()} ${name}: ${p}`);
    await page.screenshot({ path: join(out, `${name}-${page.viewportSize().width}x${page.viewportSize().height}-${colorScheme}.png`) });
  };
  const go = hash => page.evaluate(h => { location.hash = h; }, hash);
  for (const [width, height] of sizes) {
    await page.setViewportSize({ width, height });
    for (const [name, hash] of [...tabs.map(t => [t, `#/${t}`]), ...sheets.map(s => [`sheet-${s}`, `#/tune/${s}`])]) {
      if (sounds[name]) {
        await go(`${hash}/testPiano`);
        await page.getByRole('button', { name: sounds[name], exact: true }).click();
        await go(hash);
        await page.waitForTimeout(2200);
      } else {
        await go(hash);
        await page.waitForTimeout(400);
      }
      await take(name);
    }
    for (const [name, tab, start, end] of modes) {
      await go(`#/${tab}`);
      await page.getByRole('button', { name: start }).click();
      await page.waitForTimeout(400);
      await take(name);
      await page.getByRole('button', { name: end }).click();
    }
  }
  await context.close();
}

// Use it: tabs, a choice, sheets, typing, a new window size, and then a start with no network.
const context = await browser.newContext({ viewport: { width: 1180, height: 820 } });
const page = await context.newPage();
page.on('console', m => ['error', 'warning'].includes(m.type()) && problems.push(`using it: ${m.text()}`));
page.on('pageerror', e => problems.push(`using it: ${e.message}`));
const check = async (what, truth) => { if (!(await truth)) problems.push(`using it: ${what}`); };
await page.goto(home);
await page.setViewportSize({ width: 390, height: 844 });
for (const t of tabs) {
  await page.evaluate(h => { location.hash = h; }, `#/${t}`);
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, `new-${t}.png`) }); // before anything was heard
}
await page.setViewportSize({ width: 1180, height: 820 });
await page.getByRole('link', { name: 'Check' }).click();
await check('the Check tab did not open', page.evaluate(() => location.hash === '#/check'));
await page.getByRole('link', { name: 'Tune' }).click();
await page.getByText('Beats', { exact: true }).click();
await page.waitForTimeout(200);
await check('Beats was not picked', page.getByRole('radio', { name: 'Beats' }).isChecked());
await page.getByRole('button', { name: 'Settings' }).click();
await page.getByRole('dialog').waitFor();
await page.getByLabel('Name').fill('Hall grand');
await page.getByRole('spinbutton', { name: /A4/ }).fill('442');
const methods = page.getByRole('heading', { name: 'Tuning methods' });
await page.getByRole('button', { name: 'Tuning methods' }).click();
await methods.waitFor();
await page.goBack();
await page.waitForTimeout(200);
await check(`back did not return to Settings but ${await page.evaluate(() => location.hash)}`, page.evaluate(() => location.hash.endsWith('/settings')));
await page.keyboard.press('Escape');
await page.waitForTimeout(200);
const closed = () => page.evaluate(() => !document.querySelector('dialog[open]') && location.hash === '#/tune');
await check(`Escape did not close the sheet: ${await page.evaluate(() => location.hash)}`, closed());
await page.getByRole('button', { name: 'Settings' }).click();
await page.getByRole('button', { name: 'Tuning methods' }).click();
await methods.waitFor();
await page.keyboard.press('Escape');
await page.keyboard.press('Escape');
await page.waitForTimeout(400);
await check(`Escape twice did not close both sheets: ${await page.evaluate(() => location.hash)}`, closed());
await page.screenshot({ path: join(out, 'focus.png') }); // back on the button that opened them
await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(300);
for (const p of await page.evaluate(inspect)) problems.push(`after a new size: ${p}`);
await page.evaluate(() => navigator.serviceWorker.ready);
await page.waitForTimeout(500);
await context.setOffline(true);
server.closeAllConnections();
server.close();
await page.reload();
await check('it did not start without a network', page.waitForSelector('main .panel', { timeout: 5000 }).then(() => true, () => false));
await browser.close();

console.log(problems.length ? `${problems.length} to look at:\n${[...new Set(problems)].join('\n')}` : 'Nothing wrong found. Now look at the pictures.');
