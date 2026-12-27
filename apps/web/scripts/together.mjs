// The web app beside the server of backend/cluster/try.sh, in two browsers that Anna signs in on.
import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright';
const out = process.argv[2];
mkdirSync(out, { recursive: true });
const home = 'https://opentuner.example.com/';
const wrong = [];
const check = (what, holds) => { console.log(`${holds ? 'ok   ' : 'WRONG'} ${what}`); if (!holds) wrong.push(what); };
const browser = await chromium.launch({ args: ['--ignore-certificate-errors', '--host-resolver-rules=MAP opentuner.example.com:443 127.0.0.1:8444'] });
const records = page => page.evaluate(() => new Promise(ok => {
  const r = indexedDB.open('opentuner');
  r.onsuccess = () => { const all = r.result.transaction('records').objectStore('records').getAll(); all.onsuccess = () => { r.result.close(); ok(all.result.map(x => [x.key, x.text])); }; };
}));
const until = async (what, holds) => { let is = false; for (let i = 0; i < 60 && !is; i++) { is = await holds(); if (!is) await new Promise(d => setTimeout(d, 1000)); } check(what, is); return is; };
async function device(name) {
  const context = await browser.newContext({ ignoreHTTPSErrors: true, viewport: { width: 1180, height: 820 } });
  const page = await context.newPage();
  page.on('console', m => { if (m.type() === 'error') console.log(`      ${name}: ${m.text()} ${m.location().url}`); });
  page.on('request', r => { if (/kanidm|api\/v1|well-known/.test(r.url()) && !/pkg|\.js|\.css|\.wasm/.test(r.url())) console.log(`      ${name}: ${r.method()} ${r.url().split('?')[0]}`); });
  await page.goto(`${home}#/today/settings/account`);
  await page.waitForSelector('main');
  const shows = page.getByRole('textbox').filter({ visible: true });
  await until(`${name} knows its server without being told`, async () => (await records(page)).some(([k, t]) => k === 'sync' && JSON.parse(t).server === 'opentuner.example.com'));
  await page.screenshot({ path: `${out}/${name}-1.png` });
  await page.getByRole('button', { name: 'Sign in' }).last().click();
  await page.waitForURL(/kanidm/, { timeout: 20000 });
  for (let i = 0; i < 8 && !page.url().startsWith(home); i++) {
    await page.waitForLoadState('load');
    await page.screenshot({ path: `${out}/${name}-2-${i}.png` });
    const password = page.locator('input[type=password]:visible').first(), who = page.locator('input[name=username]:visible').first();
    if (await password.count()) { await password.fill(process.env.ANNA); await password.press('Enter'); }
    else if (await who.count()) { await who.fill('anna'); await who.press('Enter'); }
    else await page.locator('button[type=submit]:visible, input[type=submit]:visible, form button:visible').first().click({ timeout: 5000 }).catch(e => console.log(e.message.split('\n')[0]));
    await page.waitForTimeout(1500);
  }
  check(`${name} comes back to the app`, page.url().startsWith(home) && !page.url().includes('code='));
  await until(`${name} is in step`, async () => (await records(page)).some(([k, t]) => k === 'sync' && JSON.parse(t).inStep > 0));
  await page.screenshot({ path: `${out}/${name}-3.png` });
  return page;
}
const one = await device('one');
const two = await device('two');
await one.goto(`${home}#/clients`);
await one.getByRole('button', { name: 'New client' }).first().click();
await one.getByLabel('Name').first().fill('Mrs Together');
await one.keyboard.press('Tab');
await one.getByRole('button', { name: 'Add client' }).click();
await until('one keeps a new client', async () => (await records(one)).some(([k, t]) => k.startsWith('client/') && t.includes('Mrs Together')));
await until('and sends it', async () => !(await records(one)).some(([k, t]) => k === 'sending' && t.includes('Mrs Together')));
await one.waitForTimeout(25000);
await two.reload();
await until('two gets it from the server', async () => (await records(two)).some(([k, t]) => k.startsWith('client/') && t.includes('Mrs Together')));
await two.goto(`${home}#/clients`); await two.waitForTimeout(1000); await two.screenshot({ path: `${out}/two-4.png` });
await browser.close();
process.exit(wrong.length ? 1 : 0);
