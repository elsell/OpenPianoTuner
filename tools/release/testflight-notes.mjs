// Puts the changelog on the exact build that was just sent to TestFlight, and reads it back from Apple.
// Needs the three App Store Connect secrets, VERSION, BUILD_NUMBER and NOTES. What Apple answers is never printed: it may repeat a request.
import { createPrivateKey, sign } from 'node:crypto';
import { setTimeout as sleep } from 'node:timers/promises';

const { VERSION, BUILD_NUMBER, NOTES, APP_STORE_CONNECT_KEY_ID: kid, APP_STORE_CONNECT_ISSUER_ID: iss } = process.env;
const app = 'com.jsksell.opentuner.app', longest = 4000;
const stop = why => { console.error(why); process.exit(1); };

let key;
try { key = createPrivateKey(Buffer.from(process.env.APP_STORE_CONNECT_API_KEY_BASE64, 'base64')); } catch { stop('The App Store Connect key can\'t be read.'); }
function pass() {
  const part = v => Buffer.from(JSON.stringify(v)).toString('base64url'), now = Math.floor(Date.now() / 1000);
  const claim = `${part({ alg: 'ES256', kid, typ: 'JWT' })}.${part({ iss, iat: now, exp: now + 300, aud: 'appstoreconnect-v1' })}`;
  return `${claim}.${sign('sha256', Buffer.from(claim), { key, dsaEncoding: 'ieee-p1363' }).toString('base64url')}`;
}
async function ask(path, method = 'GET', data) {
  for (let again = 0; ; again++) {
    const answer = await fetch(`https://api.appstoreconnect.apple.com/v1/${path}`, {
      method, redirect: 'error', signal: AbortSignal.timeout(30_000), body: data && JSON.stringify({ data }),
      headers: { Authorization: `Bearer ${pass()}`, 'Content-Type': 'application/json' },
    }).catch(() => undefined);
    if (answer?.ok) return answer.json();
    if (method !== 'GET' || again === 4 || (answer && answer.status < 500 && answer.status !== 429)) stop(`App Store Connect said no (${answer?.status ?? 'no answer'}) to ${method} ${path.split('?')[0].replace(/[0-9a-f-]{20,}/, '…')}.`);
    await sleep(2000 * 2 ** again);
  }
}

const mine = (await ask(`apps?${new URLSearchParams({ 'filter[bundleId]': app, limit: '5' })}`)).data.find(a => a.attributes.bundleId === app);
if (!mine) stop(`App Store Connect has no ${app}.`);
let build;
for (let minutes = 0; !build; minutes++) {
  const found = (await ask(`builds?${new URLSearchParams({ 'filter[app]': mine.id, 'filter[version]': BUILD_NUMBER, 'filter[preReleaseVersion.version]': VERSION, limit: '2' })}`)).data;
  if (found.length > 1) stop('Two builds have this number.');
  const state = found[0]?.attributes.processingState;
  if (state === 'FAILED' || state === 'INVALID') stop('Apple could not process this build.');
  if (state === 'VALID') build = found[0];
  else if (minutes === 40) stop('Apple is still processing this build after 40 minutes. Run this job again later.');
  else await sleep(60_000);
}

const text = NOTES.trim().length <= longest ? NOTES.trim() : `${NOTES.trim().slice(0, longest - 1)}…`;
const said = async () => (await ask(`builds/${build.id}/betaBuildLocalizations?limit=50`)).data.find(l => l.attributes.locale === 'en-US');
const there = await said();
if (!there) {
  await ask('betaBuildLocalizations', 'POST', { type: 'betaBuildLocalizations', attributes: { locale: 'en-US', whatsNew: text }, relationships: { build: { data: { type: 'builds', id: build.id } } } });
} else if (there.attributes.whatsNew !== text) {
  await ask(`betaBuildLocalizations/${there.id}`, 'PATCH', { type: 'betaBuildLocalizations', id: there.id, attributes: { whatsNew: text } });
}
const now = (await said())?.attributes.whatsNew;
if (now !== text) stop('TestFlight doesn\'t show the changelog that was sent.');
console.log(`TestFlight shows this for ${VERSION} (${BUILD_NUMBER}):\n\n${now}`);
