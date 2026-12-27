// Sends a signed app bundle to Google Play's internal testing. usage: play.mjs <app.aab>
// Needs GOOGLE_PLAY_SERVICE_ACCOUNT_JSON; see docs/accounts.md. Answers from Google are never printed whole, since they may repeat a request.
import { createSign } from 'node:crypto';
import { readFileSync } from 'node:fs';

const app = 'com.jsksell.openpianotuner.app', track = 'internal';
const account = JSON.parse(process.env.GOOGLE_PLAY_SERVICE_ACCOUNT_JSON);
const part = value => Buffer.from(JSON.stringify(value)).toString('base64url');
const now = Math.floor(Date.now() / 1000);
const claim = `${part({ alg: 'RS256', typ: 'JWT' })}.${part({ iss: account.client_email, scope: 'https://www.googleapis.com/auth/androidpublisher', aud: 'https://oauth2.googleapis.com/token', iat: now, exp: now + 900 })}`;
const signature = createSign('RSA-SHA256').update(claim).sign(account.private_key, 'base64url');

async function ask(url, options = {}) {
  const answer = await fetch(url, { ...options, signal: AbortSignal.timeout(300_000) });
  const body = await answer.json().catch(() => ({}));
  if (!answer.ok) throw new Error(`Google Play said no (${answer.status}): ${String(body.error?.message ?? body.error ?? 'no reason given').slice(0, 300)}`);
  return body;
}
const { access_token } = await ask('https://oauth2.googleapis.com/token', {
  method: 'POST', body: new URLSearchParams({ grant_type: 'urn:ietf:params:oauth:grant-type:jwt-bearer', assertion: `${claim}.${signature}` }),
});
const base = `https://androidpublisher.googleapis.com/androidpublisher/v3/applications/${app}/edits`;
const headers = { Authorization: `Bearer ${access_token}` };
const json = { ...headers, 'Content-Type': 'application/json' };

// An app that has never been published only takes drafts; after its first release, builds go straight to the testers.
async function send(status) {
  const { id } = await ask(base, { method: 'POST', headers: json, body: '{}' });
  const { versionCode } = await ask(`${base.replace('/androidpublisher/', '/upload/androidpublisher/')}/${id}/bundles?uploadType=media`, {
    method: 'POST', headers: { ...headers, 'Content-Type': 'application/octet-stream' }, body: readFileSync(process.argv[2]),
  });
  await ask(`${base}/${id}/tracks/${track}`, { method: 'PUT', headers: json, body: JSON.stringify({ track, releases: [{ versionCodes: [String(versionCode)], status }] }) });
  await ask(`${base}/${id}:commit`, { method: 'POST', headers });
  return versionCode;
}
let version, status = 'completed';
try { version = await send(status); } catch (e) {
  if (!/draft/i.test(e.message)) throw e;
  status = 'draft'; version = await send(status);
}
console.log(status === 'draft'
  ? `Build ${version} is waiting as a draft. Open Internal testing in Play Console and press Start rollout; later builds go out by themselves.`
  : `Build ${version} is with the internal testers.`);
