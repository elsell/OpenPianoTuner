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
    response.writeHead(404).end();
  }
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const home = `http://localhost:${server.address().port}/`;

const sizes = [[360, 640], [390, 844], [844, 390], [820, 1180], [1180, 820], [1440, 900], [1920, 1080]];
/** The tabs of the tuning, and those of the business around it. */
const tabs = ['sweep', 'tune', 'check', 'octave', 'client'], business = ['today', 'clients', 'pianos', 'earnings'];
const sheets = ['settings', 'account', 'newPianos', 'advanced', 'methods', 'stiffness', 'plan', 'pitchRaise', 'temperament', 'piano', 'pianoSettings', 'newPiano', 'testPiano', 'recording', 'lastTuning', 'selfCheck', 'checks', 'moveStrikes', 'news', 'steps'];
/** What opens from the business tabs: pages in their place, and sheets over them. */
const fromToday = ['clientInfo', 'card', 'visit', 'inspection', 'invoice', 'report', 'shop', 'prices', 'paying', 'invoicePage', 'due', 'activity', 'clientEdit', 'pastWork', 'addressLists', 'part', 'photo', 'invoiceAdd', 'invoiceLine', 'nudge', 'pay', 'payment', 'refund', 'price', 'reminder'];
const places = [...[...business, ...tabs].map(t => [t, `#/${t}`]), ...fromToday.map(s => [`today-${s}`, `#/today/${s}`]), ...sheets.map(s => [`sheet-${s}`, `#/tune/${s}`])];
/** What a button on a tab turns the screen into, and the button that ends it. */
const modes = [['present', 'client', 'Show the client', 'Done']];
const problems = [];

/** Every graph of Tune is photographed small, large and zoomed in, at these sizes. */
const graphSizes = [[390, 844], [1440, 900]];
const graphs = ['Curve', 'Key', 'Time', 'Spectrum', 'Spectrogram', 'Partials', 'Stiffness', 'Sound', 'One partial', 'Strikes', 'Decisions', 'Trace', 'Beats'];

/** Things a picture can hide: words cut off, controls outside the window, a fixed screen that had to scroll. */
const inspect = () => {
  const found = [];
  const front = document.querySelector('dialog[open] .screen:not([style*="none"])') ?? document.querySelector('main .screen:not([style*="none"])');
  if (front.querySelector(':scope > .body[data-over]')) found.push('has to scroll');
  if (document.documentElement.scrollWidth > innerWidth) found.push('wider than the window');
  for (const e of front.querySelectorAll('button, p, h1, h2, dt, dd, label, .title, .name, .words > *, .pill')) {
    const box = e.getBoundingClientRect();
    if (!box.width || e.closest('.unseen, .graph-names, [inert]')) continue;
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
/** The test piano plays through the same path as the microphone. */
const sounds = { tune: 'Strike', check: 'Strike the check', octave: 'Strike the octave' };

const looks = ['light', 'dark'].map(async colorScheme => {
  const context = await browser.newContext({ colorScheme, deviceScaleFactor: 2, serviceWorkers: 'allow' });
  const page = await context.newPage();
  const where = () => { const { width, height } = page.viewportSize(); return `${width}x${height} ${colorScheme} ${new URL(page.url()).hash}`; };
  await fill(page);
  page.on('console', m => ['error', 'warning'].includes(m.type()) && problems.push(`${where()}: ${m.text()}`));
  page.on('pageerror', e => problems.push(`${where()}: ${e.message}`));
  await page.goto(home);
  await page.waitForSelector('main .screen');
  const take = async name => {
    for (const p of await page.evaluate(inspect)) problems.push(`${where()} ${name}: ${p}`);
    await page.screenshot({ path: join(out, `${name}-${page.viewportSize().width}x${page.viewportSize().height}-${colorScheme}.png`) });
  };
  const go = hash => page.evaluate(h => { location.hash = h; }, hash);
  for (const [width, height] of sizes) {
    await page.setViewportSize({ width, height });
    for (const [name, hash] of places) {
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
  for (const [width, height] of colorScheme === 'light' ? graphSizes : graphSizes.slice(0, 1)) {
    await page.setViewportSize({ width, height });
    for (const [i, name] of graphs.entries()) {
      await go('#/tune/testPiano');
      await page.getByRole('button', { name: 'Strike', exact: true }).click();
      await page.waitForTimeout(150);
      await go('#/tune');
      await page.waitForSelector('dialog[open]', { state: 'hidden' });
      const as = `graph-${String(i + 1).padStart(2, '0')}-${name.toLowerCase().replaceAll(' ', '-')}`;
      const graph = page.locator('.graph-page:not([inert]) .graph').filter({ has: page.getByRole('heading', { name, exact: true }) });
      await page.locator('.graph-names').getByRole('button', { name, exact: true }).click();
      await page.waitForTimeout(1200);
      await take(`${as}-small`);
      await page.getByRole('button', { name: `Make ${name} larger` }).click();
      await page.waitForTimeout(350);
      await take(`${as}-large`);
      const drawing = graph.locator('.drawing');
      if (await drawing.count()) {
        const box = await drawing.boundingBox();
        await page.mouse.move(box.x + box.width * 0.6, box.y + box.height * 0.5);
        for (let k = 0; k < 6; k++) await page.mouse.wheel(0, -60);
        await page.waitForTimeout(250);
        await take(`${as}-zoomed`);
        await page.getByRole('button', { name: 'Show it whole' }).click();
      }
      await page.getByRole('button', { name: `Make ${name} smaller` }).click();
      await page.waitForTimeout(150);
    }
  }
  await context.close();
});

// The made-up languages (words/README.md): one with long words and accents, one that runs from right to left.
const languages = () => ['en-XA', 'ar-XB'].map(async locale => {
  const context = await browser.newContext({ locale, deviceScaleFactor: 2 });
  const page = await context.newPage();
  await fill(page);
  page.on('pageerror', e => problems.push(`${locale}: ${e.message}`));
  await page.goto(`${home}#/tune/testPiano`);
  await page.waitForSelector('dialog[open] .button.primary');
  for (const [width, height] of [[390, 844], [820, 1180], [1440, 900]]) {
    await page.setViewportSize({ width, height });
    for (const [name, hash] of places) {
      if (width === 820 && /^(sheet|today)-/.test(name)) continue;
      if (sounds[name]) {
        await page.evaluate(h => { location.hash = h; }, `${hash}/testPiano`);
        await page.locator('dialog[open] .button.primary').first().click();
        await page.waitForTimeout(300);
      }
      await page.evaluate(h => { location.hash = h; }, hash);
      await page.waitForTimeout(sounds[name] ? 2000 : 400);
      for (const p of await page.evaluate(inspect)) problems.push(`${locale} ${width}x${height} ${name}: ${p}`);
      await page.screenshot({ path: join(out, `language-${locale}-${name}-${width}x${height}.png`) });
    }
  }
  if (locale === 'ar-XB') { // the graphs turn the other way
    await page.setViewportSize({ width: 390, height: 844 });
    await page.evaluate(() => { location.hash = '#/tune'; });
    await page.waitForTimeout(500);
    for (const [i, at] of [5, 12, 0].entries()) {
      const name = page.locator('.graph-names button').nth(at);
      await name.click();
      await page.waitForTimeout(1500);
      if (!(await name.evaluate(e => e.hasAttribute('aria-current')))) problems.push(`${locale}: graph ${at + 1} was picked and didn't come`);
      await page.screenshot({ path: join(out, `language-${locale}-graphs-${i + 1}.png`) });
    }
  }
  await context.close();
});

// Fingers on the graphs: a swipe turns the page, a tap makes one larger and smaller, two fingers zoom, and then one moves it.
const fingersOnGraphs = async () => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  await fill(page);
  await page.goto(`${home}#/tune`);
  await page.waitForSelector('.graphs');
  await page.waitForTimeout(800);
  const cdp = await context.newCDPSession(page);
  const send = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  const fingers = async (from, to) => {
    const under = await page.evaluate(points => points.map(([x, y]) => document.elementFromPoint(x, y)?.className ?? 'nothing'), from);
    if (under.some(u => !/taps/.test(u) && u !== '')) problems.push(`with fingers: under them is ${under.join(' and ')}, at scale ${await page.evaluate(() => visualViewport.scale)}`);
    await send('touchStart', from);
    for (let k = 1; k <= 12; k++) { await send('touchMove', from.map(([x, y], i) => [x + ((to[i][0] - x) * k) / 12, y + ((to[i][1] - y) * k) / 12])); await page.waitForTimeout(16); }
    await send('touchEnd', []);
    await page.waitForTimeout(700);
  };
  const front = () => page.locator('.graph-names [aria-current]').innerText();
  const expect = async (what, truth) => { if (!(await truth)) problems.push(`with fingers: ${what}`); };
  const middle = async () => { const b = await page.locator('.graph-pages').boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
  const start = await front();
  let [x, y] = await middle();
  for (let k = 0; k < 2; k++) await fingers([[x + 120, y]], [[x - 120, y]]); // past the list of strikes, which doesn't zoom
  const next = await front();
  await expect(`a swipe went from ${start} to ${next}`, next === 'Time');
  await page.screenshot({ path: join(out, 'fingers-swiped.png') });
  await page.touchscreen.tap(x, y);
  await page.waitForTimeout(500);
  await page.screenshot({ path: join(out, 'fingers-large.png') });
  await expect('a tap did not make it larger', page.locator('.graphs[data-big]').count());
  [x, y] = await middle();
  await fingers([[x - 30, y - 30], [x + 30, y + 30]], [[x - 110, y - 90], [x + 110, y + 90]]);
  await expect('two fingers did not zoom', page.getByRole('button', { name: 'Show it whole' }).count());
  await page.screenshot({ path: join(out, 'fingers-zoomed.png') });
  await fingers([[x + 80, y]], [[x - 80, y]]);
  await expect('a drag while zoomed turned the page', front().then(f => f === next));
  await page.screenshot({ path: join(out, 'fingers-moved.png') });
  await fingers([[x - 150, y - 90], [x + 150, y + 90]], [[x - 8, y - 8], [x + 8, y + 8]]);
  await expect('two fingers together did not show it whole', page.getByRole('button', { name: 'Show it whole' }).count().then(n => !n));
  await page.touchscreen.tap(x, y);
  await page.waitForTimeout(500);
  await expect('a tap did not make it smaller', page.locator('.graphs[data-big]').count().then(n => !n));
  await context.close();
};
// A finger lands on the small keyboard, leaves it and slides on: the key goes with it. The methods' curve stays while they scroll.
const fingersOnKeys = async () => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  await fill(page);
  await page.goto(`${home}#/check`); // where the picked key is written out
  await page.waitForTimeout(1200);
  const cdp = await context.newCDPSession(page);
  const send = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  const key = async () => { await page.waitForTimeout(150); return page.locator('.check-key, .panel .type-title').first().innerText(); };
  const box = await page.locator('.drawing.slides').boundingBox();
  const at = share => box.x + box.width * share;
  await send('touchStart', [[at(0.3), box.y + box.height * 0.8]]);
  const keys = [await key()];
  for (const share of [0.31, 0.32, 0.33, 0.34, 0.35, 0.6, 1.2]) { await send('touchMove', [[at(share), box.y - 60]]); keys.push(await key()); }
  await send('touchEnd', []);
  console.log(`a finger sliding on Check picked ${keys.join(', ')}`);
  if (keys.at(-1) !== 'C8' || new Set(keys).size < 5) problems.push('with fingers: sliding along the keyboard did not take the key along');
  await page.goto(`${home}#/tune`);
  await page.waitForTimeout(800);
  const small = await page.locator('.drawing.slides').boundingBox();
  await send('touchStart', [[small.x + 40, small.y + 20]]);
  await send('touchMove', [[small.x + 200, small.y + 90]]);
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(out, 'fingers-sliding.png') });
  await send('touchEnd', []);
  await page.goto(`${home}#/tune/methods`);
  await page.waitForTimeout(800);
  await page.getByRole('switch', { name: 'Show this sweep' }).tap();
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, 'methods-sweep.png') });
  await page.locator('dialog .body').evaluate(b => b.scrollTo(0, 420));
  await page.getByText('Light stretch table').tap();
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, 'methods-scrolled.png') });
  await context.close();
};
// A tuner's day, by hand: a new client with a piano, a visit, notes, and back to another piano from the list.
const aDay = async () => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  page.on('pageerror', e => problems.push(`business: ${e.message}`));
  await fill(page);
  await page.goto(home);
  await page.waitForSelector('main .screen');
  let n = 0;
  const shot = async name => {
    await page.waitForTimeout(400);
    for (const p of await page.evaluate(inspect)) problems.push(`business ${name}: ${p}`);
    await page.screenshot({ path: join(out, `business-${String(++n).padStart(2, '0')}-${name}.png`) });
  };
  /** What is in front: the sheet, when one is open over the page. */
  const front = async () => (await page.locator('dialog.ask[open]').count()) ? page.locator('dialog.ask[open]') : (await page.locator('dialog[open]').count()) ? page.locator('dialog[open]') : page.locator('body');
  const tap = async name => { await (await front()).getByRole('button', { name, exact: typeof name === 'string' }).filter({ visible: true }).first().tap(); await page.waitForTimeout(350); };
  const goTo = async name => { await page.getByRole('link', { name, exact: true }).tap(); await page.waitForTimeout(350); };
  const back = async () => { await page.goBack(); await page.waitForTimeout(350); };
  const expect = async (what, truth) => { if (!(await truth)) problems.push(`business: ${what}, at ${page.url().split('#')[1]}`); };
  const at = path => page.evaluate(p => location.hash === `#${p}`, path);
  const choose = (name, option) => page.locator('label.menu').filter({ has: page.getByText(name, { exact: true }), visible: true }).locator('select').selectOption(option);
  await expect('the app did not open on Today', page.getByRole('heading', { name: 'Start tuning' }).count());
  await shot('today');
  await goTo('Clients');
  await shot('clients');
  await page.getByLabel('Find').filter({ visible: true }).fill('lake');
  await shot('found');
  await tap('New client');
  await page.getByLabel('Name').filter({ visible: true }).fill('Ada Lindqvist');
  await page.getByLabel('Phone').fill('555 0190');
  await shot('new-client');
  await tap('Add client');
  await expect('a new client did not open', at('/clients/clientInfo'));
  await tap('Add a piano');
  await shot('new-piano');
  await tap('Add piano');
  await expect('a new piano did not open', at('/clients/clientInfo/card'));
  await shot('card');
  await tap('Start a visit without tuning');
  await expect('the visit did not open', at('/clients/clientInfo/card/visit'));
  await page.getByLabel('Service notes').fill('Two sticking keys.\nRegulated the let-off.');
  await shot('visit');
  // a tap on a part's name in the picture of the piano, right side, third from the top
  await page.locator('.drawing.taps').filter({ visible: true }).last().scrollIntoViewIfNeeded();
  await shot('parts');
  await page.locator('.drawing.taps').filter({ visible: true }).last().tap({ position: { x: 300, y: 75 } });
  await page.waitForTimeout(400);
  await expect('tapping a part did not open it', at('/clients/clientInfo/card/visit/part'));
  await (await front()).locator('.segmented').filter({ visible: true }).getByText('Needs work').tap();
  await (await front()).getByRole('textbox', { name: 'Note', exact: true }).filter({ visible: true }).fill('Two are rusty.');
  const [chooser] = await Promise.all([page.waitForEvent('filechooser'), tap('Choose photos')]);
  await chooser.setFiles(fileURLToPath(new URL('../../../review/photos/strings.jpg', import.meta.url)));
  await page.waitForTimeout(1200);
  await expect('the photo is not there', front().then(f => f.locator('img.photo').filter({ visible: true }).count()).then(n => n === 1));
  await shot('part');
  await (await front()).locator('.photos button').filter({ visible: true }).first().tap();
  await page.waitForTimeout(400);
  await shot('photo');
  await tap('Close');
  await expect('closing the photo did not leave the visit open', at('/clients/clientInfo/card/visit'));
  await tap(/^(Everything|The rest) is fine$/);
  await tap(/^Checklist/);
  await shot('checklist');
  await tap('Back');
  // paid on the spot: a tip, and more cash than it costs
  const tile = async name => { await (await front()).locator('.tiles label').filter({ hasText: name, visible: true }).first().tap(); await page.waitForTimeout(300); };
  const says = words => page.getByText(words).filter({ visible: true }).count().then(n => n > 0);
  const type = async (name, what) => { const box = (await front()).getByLabel(name).filter({ visible: true }).first(); await box.fill(what); await page.waitForTimeout(150); return box; };
  await tap('Make an invoice');
  await tap('Add to the invoice');
  await tap(/^Piano tuning/);
  await tap(/^Piano tuning/);
  await type('Price', '180');
  await shot('invoice-line');
  await page.goBack();
  await tap('Add to the invoice');
  await tap(/^Repair, by the hour/);
  await tap('Add to the invoice');
  await tap('Discount');
  await shot('discount');
  await page.goBack();
  await expect('180 and 85, less 10%, with 6.25% on the repair, is not $243.28', says('$243.28'));
  await shot('invoice');
  await tap('As your client gets it');
  await shot('invoice-page');
  await page.goBack();
  const [file] = await Promise.all([page.waitForEvent('download'), tap('Send')]);
  await expect(`the invoice is called ${file.suggestedFilename()}`, /^Invoice \d+ Ada Lindqvist\.pdf$/.test(file.suggestedFilename()));
  await file.saveAs(join(out, 'invoice.pdf'));
  await tap('Take payment');
  await shot('pay');
  await tile('20%');
  await tile('Cash');
  await tile('$300.00');
  await expect('the change is not $9.02', says('Give back $9.02'));
  await shot('pay-cash');
  await tile('Venmo');
  await page.locator('.drawing[aria-label^="Code that opens"]').filter({ visible: true }).scrollIntoViewIfNeeded();
  await shot('pay-venmo');
  await tile('Check');
  // not left before the button is pressed, and it counts all the same
  await type('Paying now', '100');
  await tap(/^Mark \$/);
  await expect('100 and a tip of 20% before tax is not $119.61', says('Check, $119.61'));
  await shot('pay-done');
  await tap('Done');
  await expect('done did not go back to the invoice', at('/clients/clientInfo/card/visit/invoice'));
  await shot('invoice-part-paid');
  await tap('Ask for the payment');
  await shot('nudge');
  await page.goBack();
  await tap(/^Check/);
  await tap('Give money back');
  await type('Amount', '20');
  await shot('refund');
  await tap(/^Mark \$20\.00/);
  await expect('giving back did not go to the invoice', at('/clients/clientInfo/card/visit/invoice'));
  await expect('what was given back is owed again', says('$143.28'));
  // a payment that was a mistake: asked about first, and owed again
  await tap(/^Check/);
  await tap('Delete this payment');
  await expect('nothing asks before a payment goes', page.locator('dialog.ask[open]').count());
  await shot('ask-payment');
  await tap('Cancel');
  await expect('Cancel deleted it', page.locator('dialog.ask[open]').count().then(n => !n));
  await tap('Delete this payment');
  await page.keyboard.press('Escape');
  await page.waitForTimeout(300);
  await expect('Escape is no way out of the question', page.locator('dialog.ask[open]').count().then(n => !n));
  await expect('Escape closed the payment under the question', at('/clients/clientInfo/card/visit/invoice/payment'));
  await tap('Delete this payment');
  await tap('Delete');
  await expect('a deleted payment did not lead back to the invoice', at('/clients/clientInfo/card/visit/invoice'));
  await expect('the invoice is not owed in full again', says('$243.28'));
  await shot('invoice-owed-again');
  await back();
  await expect('back did not go to the visit', at('/clients/clientInfo/card/visit'));
  await tap('Start tuning');
  await expect('tuning a new piano did not go to its sweep', at('/sweep'));
  await shot('sweep');
  await tap("Ada Lindqvist's piano");
  await shot('piano');
  await tap(/^This visit/);
  await expect('the visit is not a sheet over the tuning', at('/sweep/piano/visit'));
  await expect('the notes are not there', page.getByLabel('Service notes').filter({ visible: true }).inputValue().then(v => v.startsWith('Two sticking')));
  await tap('Close');
  await tap('Leave the tuning');
  await expect('leaving the tuning did not lead to the visit', at('/today/visit'));
  await tap('Back');
  await expect('back did not lead to Today', at('/today'));
  await shot('today-at-work');
  await tap('Go on tuning');
  await expect('going on did not lead to the tuning', at('/sweep'));
  await back();
  await expect('the browser\'s back did not lead out of the tuning', at('/today'));
  await tap(/^Everyone who is due/);
  await shot('due');
  await tap(/^Ingrid/);
  await shot('reminder');
  await tap("Open this piano's page");
  await tap('Start tuning');
  await expect('starting a visit did not go to its sweep', at('/sweep'));
  await tap('Leave the tuning');
  await expect('leaving a tuning with nothing in it did not lead to Today', at('/today'));
  await tap('Everything you did');
  await shot('activity');
  await goTo('Pianos');
  await shot('pianos');
  await tap(/^Dance studio/);
  await expect('a piano did not open its page', at('/pianos/card'));
  await goTo('Pianos');
  await expect('its own tab did not lead back to the list', at('/pianos'));
  await goTo('Earnings');
  await shot('earnings');
  await context.close();
};
// An address that is suggested while it is typed, with the list of a small state from where the real app gets it, and then offline.
const addresses = async () => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  const told = [];
  page.on('request', r => { if (!r.url().startsWith(home)) told.push(r.url()); });
  page.on('pageerror', e => problems.push(`addresses: ${e.message}`));
  const shot = async name => {
    await page.waitForTimeout(400);
    for (const p of await page.evaluate(inspect)) problems.push(`addresses ${name}: ${p}`);
    await page.screenshot({ path: join(out, `address-${name}.png`) });
  };
  const expect = async (what, truth) => { if (!(await truth)) problems.push(`addresses: ${what}`); };
  const button = name => page.getByRole('button', { name }).filter({ visible: true }).first();
  await fill(page);
  await page.goto(`${home}#/clients`);
  await button('New client').tap();
  const field = page.getByLabel('Address').filter({ visible: true });
  await page.getByLabel('Name').filter({ visible: true }).fill('Ada Lindqvist');
  await field.tap();
  await page.keyboard.type('12 ch');
  await shot('1-offer');
  await button(/^Suggest addresses/).tap();
  await shot('2-lists');
  await button(/^Vermont/).tap();
  await page.locator('.item.selected').filter({ hasText: 'Vermont' }).waitFor({ timeout: 30_000 });
  await shot('3-list-kept');
  await page.goBack();
  await context.setOffline(true);
  await field.tap();
  await page.keyboard.press('End');
  await page.keyboard.type('urch st, burl');
  await shot('4-suggested');
  await page.keyboard.press('Tab');
  await expect('the keyboard does not reach the suggestions', page.evaluate(() => /Burlington, VT/.test(document.activeElement?.textContent ?? '')));
  await button(/Burlington, VT/).tap();
  await shot('5-picked');
  await expect(`it became ${await field.inputValue()}`, field.inputValue().then(v => v === '12 Church St\nBurlington, VT 05401'));
  await expect('the suggestions stayed', button(/^12 Church/).count().then(n => !n));
  await field.fill('Farmhouse behind the mill');
  await expect('an address by hand did not stay', field.inputValue().then(v => v === 'Farmhouse behind the mill'));
  await button('Add client').tap();
  await expect('the client has no way to the address', button(/Farmhouse behind the mill/).waitFor({ timeout: 3000 }).then(() => true, () => false));
  // the tuner's own address, on invoices
  await page.evaluate(() => { location.hash = '#/today/shop'; });
  await field.fill('12 church street suite 3, burlington');
  await button(/Burlington, VT/).tap();
  await shot('6-own');
  await expect(`the tuner's own address became ${await field.inputValue()}`, field.inputValue().then(v => v === '12 Church St Suite 3\nBurlington, VT 05401'));
  console.log(`while addresses were typed, the app asked for ${told.join(', ') || 'nothing'}`);
  await context.close();
};
// A list of earlier work: pasted, looked at, added, and taken out again. Then the same from a file, where a line can't be read.
const pastWork = async () => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  page.on('pageerror', e => problems.push(`past work: ${e.message}`));
  const shot = async name => {
    await page.waitForTimeout(400);
    for (const p of await page.evaluate(inspect)) problems.push(`past work ${name}: ${p}`);
    await page.screenshot({ path: join(out, `past-${name}.png`), fullPage: false });
  };
  const button = name => page.getByRole('button', { name }).filter({ visible: true }).first();
  const says = async words => { if (!(await page.getByText(words).filter({ visible: true }).first().waitFor({ timeout: 3000 }).then(() => true, () => false))) problems.push(`past work: it does not say ${words}`); };
  await fill(page);
  await page.goto(`${home}#/clients`);
  await button('Add past visits').tap();
  await shot('1-empty');
  const list = 'Date\tCustomer\tCharge\tNotes\n2/23/2025\tAda Bell\t$75.00\tTuning\n4/3/2025\tAda Bell\t$95.00\tTuning\n2/7/2026\tRuth Hale\t$150.00\tTuning; A=435. Payment via Venmo\n4/4/2026\tEli Ford\t$0.00\tFollow-up. Ended up tuning all of it again.';
  await page.getByLabel('Your list').filter({ visible: true }).fill(list);
  await says('4 visits for 3 clients, $320.00 in all');
  await says(/^1 of these clients is in the app already/);
  await page.waitForTimeout(700);
  if (await page.getByLabel('Your list').filter({ visible: true }).count()) problems.push('past work: a pasted list is still in the way');
  await shot('2-found');
  await button('Add 4 visits').tap();
  await says('4 visits are in the app now.');
  await shot('3-added');
  await button(/4 visits/).tap();
  await shot('4-ask');
  await button('Cancel').tap();
  const [chooser] = await Promise.all([page.waitForEvent('filechooser'), button('Open a CSV file').tap()]);
  await chooser.setFiles({ name: 'work.csv', mimeType: 'text/csv', buffer: Buffer.from(`${list.replaceAll('\t', ';')}\n;Eli Ford;80;Tuning\n5/4/2026;Eli Ford;80;Tuning`) });
  await says('1 visit for 1 client, $80.00 in all');
  await says('No date');
  await shot('5-again');
  await button(/4 visits/).tap();
  await button('Take out').tap();
  await says('It is all out again.');
  await page.goBack();
  if (await button(/^Ada Bell/).count()) problems.push('past work: a client taken out is still there');
  await shot('6-out');
  await context.close();
};
const asks = async () => {
  for (const [colorScheme, width, height, locale] of [['light', 390, 844, 'en-US'], ['dark', 390, 844, 'es-ES'], ['light', 1180, 820, 'en-US'], ['light', 390, 844, 'ar-XB'], ['light', 360, 640, 'en-XA']]) {
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, colorScheme, locale });
    const page = await context.newPage();
    page.on('pageerror', e => problems.push(`asks: ${e.message}`));
    await fill(page);
    await page.goto(`${home}#/earnings/report`);
    await page.waitForTimeout(1500);
    const shot = name => page.screenshot({ path: join(out, `asks-${locale}-${width}-${colorScheme}-${name}.png`) });
    const list = page.locator('main .list .item').filter({ visible: true });
    const row = page.locator('main button.item').filter({ visible: true }).first();
    await row.scrollIntoViewIfNeeded(); await shot('1-report');
    await row.click(); await page.waitForTimeout(500); await shot('2-payment');
    const d = page.locator('dialog.sheet .button.destructive').filter({ visible: true }).last();
    await d.scrollIntoViewIfNeeded(); await shot('3-bottom'); await d.click(); await page.waitForTimeout(400); await shot('4-ask');
    for (const p of await page.evaluate(inspect)) problems.push(`asks ${locale} ${width}: ${p}`);
    await context.close();
  }
};
for (const r of await Promise.allSettled([asks(), aDay(), pastWork()])) if (r.reason) problems.push(r.reason.message);
console.log(problems.join('\n') || 'nothing wrong'); process.exit(0);
for (const r of await Promise.allSettled([...looks, fingersOnGraphs(), fingersOnKeys(), aDay(), addresses(), pastWork()])) if (r.reason) problems.push(`stopped early: ${r.reason.message}`);

// The two screens that look different for someone who is signed in.
const signedInLooks = async () => {
  const context = await browser.newContext({ deviceScaleFactor: 2 });
  const page = await context.newPage();
  await fill(page, signedIn());
  await page.goto(`${home}#/tune/settings`);
  for (const [width, height] of [[390, 844], [820, 1180], [1440, 900]]) {
    await page.setViewportSize({ width, height });
    for (const name of ['settings', 'account']) {
      await page.evaluate(h => { location.hash = h; }, `#/tune/${name}`);
      await page.waitForTimeout(1500);
      for (const p of await page.evaluate(inspect)) problems.push(`signed in ${width}x${height} ${name}: ${p}`);
      await page.screenshot({ path: join(out, `signed-in-${name}-${width}x${height}.png`) });
    }
  }
  if (!(await page.getByText('In step').count())) problems.push('signed in: it does not say that it is in step');
  await context.close();
};
for (const r of await Promise.allSettled([signedInLooks()])) if (r.reason) problems.push(`stopped early: ${r.reason.message}`);

for (const r of await Promise.allSettled(languages())) if (r.reason) problems.push(`stopped early: ${r.reason.message}`);

// Use it: tabs, a choice, sheets, typing, a new window size, and then a start with no network.
const context = await browser.newContext({ viewport: { width: 1180, height: 820 } });
const page = await context.newPage();
page.on('console', m => ['error', 'warning'].includes(m.type()) && problems.push(`using it: ${m.text()}`));
page.on('pageerror', e => problems.push(`using it: ${e.message}`));
const check = async (what, truth) => { if (!(await truth)) problems.push(`using it: ${what}`); };
await page.goto(home);
await page.setViewportSize({ width: 390, height: 844 });
for (const t of [...business, ...tabs]) {
  await page.evaluate(h => { location.hash = h; }, `#/${t}`);
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, `new-${t}.png`) }); // before anything was heard
}
await page.setViewportSize({ width: 1180, height: 820 });
await page.evaluate(() => { location.hash = '#/tune'; });
await page.getByRole('link', { name: 'Check' }).click();
await check('the Check tab did not open', page.evaluate(() => location.hash === '#/check'));
await page.getByRole('link', { name: 'Tune' }).click();
await page.getByRole('button', { name: 'Tune without it this visit' }).click(); // a new piano is swept first
await page.locator('.segmented').getByText('Beats', { exact: true }).click();
await page.waitForTimeout(200);
await check('Beats was not picked', page.getByRole('radio', { name: 'Beats' }).isChecked());
await page.getByRole('button', { name: 'Practice piano' }).click();
await page.getByRole('dialog').waitFor();
await page.getByRole('button', { name: 'Piano settings' }).click();
await page.getByLabel('Name').fill('Hall grand');
await page.getByRole('spinbutton', { name: /A4/ }).fill('442');
const methods = page.getByRole('heading', { name: 'Tuning methods' });
await page.getByRole('button', { name: 'Tuning methods' }).click();
await methods.waitFor();
await page.goBack();
await page.waitForTimeout(200);
await check(`back did not return to the piano's settings but ${await page.evaluate(() => location.hash)}`, page.evaluate(() => location.hash.endsWith('/pianoSettings')));
await page.keyboard.press('Escape');
await page.keyboard.press('Escape');
await page.waitForTimeout(300);
const closed = () => page.evaluate(() => !document.querySelector('dialog[open]') && location.hash === '#/tune');
await check(`Escape did not close the sheet: ${await page.evaluate(() => location.hash)}`, closed());
await page.getByRole('button', { name: 'Hall grand' }).click();
await page.getByRole('button', { name: 'Piano settings' }).click();
await page.getByRole('button', { name: 'Tuning methods' }).click();
await methods.waitFor();
await page.keyboard.press('Escape');
await page.keyboard.press('Escape');
await page.keyboard.press('Escape');
await page.waitForTimeout(400);
await check(`Escape three times did not close all sheets: ${await page.evaluate(() => location.hash)}`, closed());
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
