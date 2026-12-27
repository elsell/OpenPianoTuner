// Tries the web app the way a server hands it out: its headers, the microphone and the core under them, and the way an open window comes
// to a newer version. It needs the app running at an address, and a command that puts a newer build in its place.
//   node scripts/online.mjs http://localhost:8000/ 'docker rm -f old && docker run ... new'
import { execSync } from 'node:child_process';
import { chromium } from 'playwright';

const [home, renew] = process.argv.slice(2);
const wrong = [];
const check = (what, holds) => {
  console.log(`${holds ? 'ok   ' : 'WRONG'} ${what}`);
  if (!holds) wrong.push(what);
};

const get = (path, headers = {}) => fetch(new URL(path, home), { headers, redirect: 'manual' });
const front = await get('');
check('the page is asked for again each time', front.status === 200 && front.headers.get('cache-control') === 'no-cache');
check('the page says what it may do', front.headers.get('content-security-policy')?.includes("script-src 'self' 'wasm-unsafe-eval'") && front.headers.get('permissions-policy')?.includes('microphone=(self)'));
check("an unchanged page isn't sent twice", (await get('', { 'if-none-match': front.headers.get('etag') })).status === 304);
const core = await get(/assets\/[\w.-]+\.wasm/.exec(await (await get('sw.js')).text())[0]);
check('the core comes as what it is, small, and is kept', core.headers.get('content-type') === 'application/wasm' && core.headers.get('content-encoding') === 'gzip' && core.headers.get('cache-control').includes('immutable'));
check("what isn't the app's is a plain 404", (await get('api/v1/libraries')).status === 404 && (await get('.well-known/openid-configuration')).status === 404);

const browser = await chromium.launch({ executablePath: process.env.CHROMIUM, args: ['--no-sandbox', '--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'] });
const context = await browser.newContext({ permissions: ['microphone'], viewport: { width: 390, height: 844 } });
await context.clock.install();
const page = await context.newPage();
// The app asks here where to sign in, and GitHub for newer screens. Neither has to be there.
page.on('console', m => { if (m.type() === 'error' && !/openid-configuration|raw\.githubusercontent/.test(m.text() + m.location().url)) wrong.push(m.text()); });
page.on('pageerror', e => wrong.push(String(e)));
const started = () => page.waitForSelector('main .panel', { timeout: 10_000 }).then(() => true, () => false);
const build = () => page.evaluate(() => document.querySelector('script[type=module]').src);
const isSame = () => page.evaluate(() => window.same === true);
/** Looks for a newer version now, not in an hour. */
const waits = () => page.evaluate(async () => {
  const kept = await navigator.serviceWorker.getRegistration();
  await kept.update();
  if (!kept.waiting) await new Promise(done => kept.installing ? kept.installing.addEventListener('statechange', done, { once: true }) : done());
  return !!kept.waiting;
});
const pianos = () => page.evaluate(() => new Promise((ok, no) => {
  const r = indexedDB.open('openpianotuner');
  r.onerror = () => no(r.error);
  r.onsuccess = () => {
    const all = r.result.transaction('records').objectStore('records').getAllKeys();
    all.onsuccess = () => { r.result.close(); ok(all.result.filter(k => /^(piano|visit)\//.test(k)).sort().join()); };
  };
}));

await page.goto(`${home}#/sweep`);
check('it opens', await started());
await page.evaluate(() => { window.same = true; return navigator.serviceWorker.ready; });
const first = await build();
const mic = title => page.locator('main').getByRole('button', { name: title, exact: true }).first();
await mic('Listen').click({ timeout: 10_000 });
check('it listens', await mic('Stop').waitFor({ timeout: 10_000 }).then(() => true, () => false));
await page.waitForTimeout(1000);
const before = await pianos();
check('there is a piano to lose', before.includes('piano/'));

execSync(renew, { stdio: 'inherit' });
for (let i = 0; i < 100 && !(await get('').then(r => r.ok, () => false)); i++) await new Promise(done => setTimeout(done, 100));
check('it finds the newer version and lets it wait', await waits());
await page.clock.fastForward('45:00');
await page.waitForTimeout(1500);
check('nothing changes while it listens, however long', (await isSame()) && (await build()) === first);
await mic('Stop').click();
await page.clock.fastForward('10:00');
await page.waitForTimeout(1500);
check('nothing changes soon after a touch', await isSame());
const moved = page.waitForEvent('load', { timeout: 10_000 }).then(() => true, () => false);
await page.clock.fastForward('25:00');
check('half an hour after the last touch it moves', (await moved) && (await started()) && (await build()) !== first);
check('to the same place, with the same pianos', page.url().endsWith('#/sweep') && (await pianos()) === before);
await context.setOffline(true);
await page.reload();
check('it opens without a connection', await started());
await browser.close();
console.log(wrong.length ? `Wrong:\n${wrong.join('\n')}` : 'All of it works.');
process.exit(wrong.length ? 1 : 0);
