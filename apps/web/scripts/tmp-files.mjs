import { createServer } from 'node:http';
import { readFileSync, writeFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { chromium } from 'playwright';
const dist = resolve('dist'), kinds = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml' };
const changes = [], files = new Map(); let n = 0, log = [];
const server = createServer(async (q, r) => {
  const parts = []; for await (const c of q) parts.push(c); const body = Buffer.concat(parts);
  const url = new URL(q.url, 'http://x'), p = url.pathname;
  const json = (s, v) => r.writeHead(s, { 'content-type': 'application/json' }).end(JSON.stringify(v));
  if (p.startsWith('/accounts') || p.startsWith('/api')) log.push(`${q.method} ${p} ${body.length}`);
  if (p === '/accounts/token') return json(200, { access_token: 't', expires_in: 900 });
  if (p === '/api/v1/libraries') return json(200, { id: 'lib' });
  let m;
  if (p === '/api/v1/libraries/lib/changes') {
    if (q.method === 'PUT') { const c = JSON.parse(body); if (!changes.some(x => x.change_id === c.change_id)) changes.push({ id: `r${++n}`, received_at: new Date(Date.UTC(2026,11,27) + n * 1000).toISOString(), ...c }); return json(201, {}); }
    return json(200, { items: changes.map(({ id, change_id, received_at }) => ({ id, change_id, received_at })), next: null });
  }
  if ((m = p.match(/changes\/(r\d+)$/))) return json(200, changes.find(c => c.id === m[1]));
  if (p === '/api/v1/libraries/lib/files') {
    if (q.method === 'GET') return json(200, { items: [] });
    const { name } = JSON.parse(body); if (!files.has(name)) files.set(name, { id: `f${++n}` });
    const f = files.get(name); return json(200, { id: f.id, content: { state: f.body ? 'ready' : 'empty' } });
  }
  if ((m = p.match(/files\/(f\d+)(\/content)?$/))) {
    const [name, f] = [...files].find(x => x[1].id === m[1]) ?? [];
    if (!f) return json(404, {});
    if (q.method === 'PUT') { f.body = body; f.kind = q.headers['content-type']; return r.writeHead(204).end(); }
    if (q.method === 'DELETE') { files.delete(name); return r.writeHead(204).end(); }
    return f.body ? r.writeHead(200, { 'content-type': f.kind }).end(f.body) : json(404, {});
  }
  try { const path = join(dist, p.replace(/\/$/, '/index.html')); const file = readFileSync(path); r.writeHead(200, { 'content-type': kinds[extname(path)] ?? 'application/octet-stream' }).end(file); } catch { r.writeHead(404).end(); }
});
await new Promise(d => server.listen(0, '127.0.0.1', d));
const home = `http://localhost:${server.address().port}/`;
const browser = await chromium.launch({ args: ['--autoplay-policy=no-user-gesture-required'] });
const old = readFileSync(process.argv[2], 'utf8').trim().split('\n').map(l => JSON.parse(l));
async function open(records) {
  const page = await (await browser.newContext({ viewport: { width: 390, height: 844 } })).newPage();
  page.on('pageerror', e => console.log('PAGE ERROR', e.message)); page.on('console', m => m.type() === 'error' && console.log('CONSOLE', m.text()));
  await page.goto(`${home}nothing-here`);
  await page.evaluate(records => new Promise((ok, no) => { const r = indexedDB.open('opentuner', 1); r.onupgradeneeded = () => r.result.createObjectStore('records', { keyPath: 'key' }); r.onsuccess = () => { const t = r.result.transaction('records', 'readwrite'); for (const { key, text, blob = '' } of records) t.objectStore('records').put({ key, text, blob: Uint8Array.from(blob.match(/../g) ?? [], h => parseInt(h, 16)) }); t.oncomplete = () => { r.result.close(); ok(); }; }; }), records);
  await page.goto(home); await page.waitForSelector('main .screen'); return page;
}
const all = page => page.evaluate(() => new Promise(ok => { const r = indexedDB.open('opentuner', 1); r.onsuccess = () => { const g = r.result.transaction('records').objectStore('records').getAll(); g.onsuccess = () => { r.result.close(); ok(g.result.map(x => [x.key, x.blob.length])); }; }; }));
const signed = [{ key: 'sync', text: JSON.stringify({ v: 1, server: new URL(home).host }) }, { key: 'sign-in', text: JSON.stringify({ pass: 'p' }) }];
const say = (w, ok) => console.log(ok ? 'ok   ' : 'WRONG', w);
const a = await open([...old, ...signed]);
await a.waitForTimeout(12000);
const here = (await all(a));
say(`old sounds are files now: ${here.filter(k => k[0].startsWith('sound/')).length}, none in records`, here.filter(k => k[0].startsWith('sound/')).length >= 5 && !here.some(k => /^(clip|piece)\//.test(k[0]) && k[1]));
say(`server has them: ${files.size}`, [...files.values()].every(f => f.body?.subarray(0, 4).toString() === 'fLaC') && files.size === here.filter(k => k[0].startsWith('sound/')).length);
await a.goto(`${home}#/tune/account`); await a.waitForTimeout(800); await a.screenshot({ path: ''+process.argv[3]+'/files-account.png' });
await a.reload(); await a.waitForSelector('main .screen'); await a.waitForTimeout(1500);
const b = await open(signed); await b.waitForTimeout(9000);
const there = await all(b);
say(`the other browser fetched ${there.filter(k => k[0].startsWith('sound/')).length} sounds of the newest visits`, there.filter(k => k[0].startsWith('sound/')).length >= 4);
await b.evaluate(() => { const start = AudioBufferSourceNode.prototype.start; AudioBufferSourceNode.prototype.start = function (...x) { window.played = this.buffer?.length; return start.apply(this, x); }; });
await b.goto(`${home}#/client`); await b.waitForTimeout(800); await b.getByRole('button', { name: /Play/ }).first().click().catch(e => console.log(e.message.split('\n')[0])); await b.waitForTimeout(1500);
console.log('played samples', await b.evaluate(() => window.played)); await b.screenshot({ path: ''+process.argv[3]+'/files-client.png' });
console.log(log.length, 'requests', log.slice(-3)); await browser.close(); server.close();
