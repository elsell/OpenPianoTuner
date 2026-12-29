// Works out from the commits since the last release what the next version is and what to say about it. docs/releases.md explains it.
//   node tools/release/plan.mjs                    the next version and its changelog
//   node tools/release/plan.mjs --github           the same, for the Deliver workflow
//   node tools/release/plan.mjs --news             what What's new in the app would say, for OPENPIANOTUNER_NEWS
//   node tools/release/plan.mjs --check <base>     whether every commit since <base> is worded so that a release can come of it
//   node tools/release/plan.mjs --message <file>   the same for one message, which is what tools/hooks/commit-msg asks
import { execFileSync } from 'node:child_process';
import { appendFileSync, readFileSync } from 'node:fs';

const repository = 'https://github.com/elsell/OpenPianoTuner';
/** What a kind of commit makes of the version, and what its changes are called in a changelog. Kinds without a name stay out of it. */
const kinds = { feat: ['minor', 'New'], fix: ['patch', 'Fixed'], perf: ['patch', 'Faster'], refactor: [], docs: [], test: [], build: [], ci: [], chore: [], revert: ['patch', 'Taken back'] };

const git = (...args) => execFileSync('git', args, { encoding: 'utf8', maxBuffer: 1 << 26 }).trim();
const stop = (...lines) => { console.error(lines.join('\n')); process.exit(1); };

/** Reads one commit message. `wrong` says what is the matter with it. */
function read(message) {
  // names-ok: what commits before 0.18.0 called the app, and What's new still tells of them
  const [subject, ...rest] = message.trim().replaceAll('OpenTuner', 'Open Piano Tuner').split(/\r?\n/);
  const [, kind, breaking, title] = /^([a-z]+)(?:\([\w .,/-]+\))?(!)?: (\S.*)$/.exec(subject) ?? [];
  const at = rest.indexOf('Release notes:');
  const notes = [];
  if (at >= 0) for (const line of rest.slice(at + 1)) {
    if (/^- \S/.test(line)) notes.push(line.slice(2).trim());
    else if (/^ +\S/.test(line) && notes.length) notes.push(`${notes.pop()} ${line.trim()}`); // a long line goes on under itself
    else break;
  }
  const as = rest.map(l => /^Release-As: (\d+\.\d+\.\d+)$/.exec(l)?.[1]).find(Boolean);
  const [bump, section] = kinds[kind] ?? [];
  const wrong = !kinds[kind] ? `it has to start with one of ${Object.keys(kinds).join(', ')} and a colon, like "fix: The meter no longer sticks"`
    : bump && !notes.length ? `a ${kind} needs a line "Release notes:" with, right under it, "- " lines that say what changed for someone using the app`
    : undefined;
  return { subject, kind, bump: breaking || rest.some(l => l.startsWith('BREAKING CHANGE:')) ? 'major' : bump, section, notes, as, wrong };
}
/** Commits that are on main with words no release can come of, and what kind each is. Their history stays as it is. Only for one that changes
 *  nothing for someone using the app: anything else has to be announced. */
const late = { '7b1c08580': 'build' }; // the names of the server's own jobs
/** Commits, the oldest first. A merge says nothing of its own. */
const commits = range => git('log', '--reverse', '--no-merges', '--format=%h%x01%B%x00', range).split('\0').map(c => c.trim()).filter(Boolean)
  .map(c => { const [hash, message] = c.split('\x01'); const kind = late[Object.keys(late).find(h => hash.startsWith(h) || h.startsWith(hash))]; return { hash, ...read(kind ? `${kind}: ${message}` : message) }; });
const complain = bad => stop('These commits aren\'t worded as docs/releases.md asks:', ...bad.map(c => `  ${c.hash} ${c.subject}\n    ${c.wrong}`));

const [mode, given] = process.argv.slice(2);
if (mode === '--message') {
  const message = readFileSync(given, 'utf8').replace(/^#.*\n?/gm, '');
  const c = read(message);
  if (!/^(Merge|fixup!|squash!) /.test(message) && c.wrong) stop(`This message won't do: ${c.wrong}. See docs/releases.md.`);
  process.exit();
}

const tags = git('tag', '--merged', 'HEAD', '--list', 'v[0-9]*', '--sort=-v:refname').split('\n').filter(t => /^v\d+\.\d+\.\d+$/.test(t));
const last = tags[0];
/** The history before releases were worked out this way is written differently, and stays as it is. */
const first = `${git('log', '--diff-filter=A', '--format=%H', '--', 'tools/release/plan.mjs').split('\n').at(-1)}^`;
const start = last ?? first;

if (mode === '--check') {
  const bad = commits(`${start}..HEAD`).filter(c => c.wrong && (!given || !new Set(git('rev-list', given).split('\n').map(h => h.slice(0, c.hash.length))).has(c.hash)));
  if (bad.length) complain(bad);
  console.log('Every commit is worded well.');
  process.exit();
}

const all = commits(`${start}..HEAD`), bad = all.filter(c => c.wrong);
if (bad.length) complain(bad); // or a change would go out without a word, or not at all
const before = (last ?? 'v0.0.0').slice(1).split('.').map(Number);
// Until a person calls it 1.0, a change that breaks something counts like a new feature.
const bumps = all.map(c => (c.bump === 'major' && !before[0] ? 'minor' : c.bump));
const bump = ['major', 'minor', 'patch'].find(b => bumps.includes(b));
const [major, minor, patch] = before;
const next = { major: [major + 1, 0, 0], minor: [major, minor + 1, 0], patch: [major, minor, patch + 1] }[bump] ?? before;
const called = all.map(c => c.as).findLast(Boolean) ?? next.join('.');
const calls = called !== before.join('.');

/** Whether all that changed since the last release can reach the apps people have as newer screens and words (docs/screens.md). */
const fits = at => { try { return JSON.parse(git('show', `${at}:apps/web/src/generated/screens.json`)).fits; } catch { return undefined; } };
const travels = /^(design\/screens\/|words\/(?!.*device\.ftl$)|core\/crates\/app\/(words\/|src\/words\/generated\.rs$|src\/generated\.rs$)|apps\/.*\/screens\.json$)/;
const screensOnly = calls && !!process.env.SCREENS_KEY && !!last && !!fits(last) && fits(last) === fits('HEAD')
  && git('diff', '--name-only', last, 'HEAD', '--', 'apps', 'core', 'design', 'words').split('\n').every(f => travels.test(f));
const release = calls && !screensOnly, version = release ? called : before.join('.');

const sections = Object.values(kinds).map(k => k[1]).filter(Boolean).map(name => [name, [...new Set(all.filter(c => c.section === name).flatMap(c => c.notes))]]).filter(s => s[1].length);
const plain = sections.map(([name, notes]) => `${name}\n${notes.map(n => `- ${n}`).join('\n')}`).join('\n\n');
const page = sections.map(([name, notes]) => `### ${name}\n\n${notes.map(n => `- ${n}`).join('\n')}`).join('\n\n')
  + `\n\n${last ? `[Every change since ${last.slice(1)}](${repository}/compare/${last}...v${version})` : `[Every change so far](${repository}/commits/v${version})`}`;

/** For the app's own What's new: a line for each note of the newest versions, with the version, the day and the kind of commit, in the order of the changelog. */
const day = when => new Date(when).toISOString().slice(0, 10);
const order = Object.keys(kinds);
const told = (name, when, some) => [...new Set(some.filter(c => c.section).toSorted((a, b) => order.indexOf(a.kind) - order.indexOf(b.kind))
  .flatMap(c => c.notes.map(n => [name, day(when), c.kind, n].join('\t'))))];
const news = [
  ...(release ? told(version, Date.now(), all) : []),
  ...tags.slice(0, 30).flatMap((tag, i) => told(tag.slice(1), git('log', '-1', '--format=%cI', tag), commits(`${tags[i + 1] ?? first}..${tag}`))),
].join('\n');
const screensNews = screensOnly ? told(version, Date.now(), all).join('\n') : '';

if (mode === '--news') {
  console.log(news);
  process.exit();
}
if (mode === '--github') {
  const out = { release, version, notes: plain, page, news, 'screens-news': screensNews };
  appendFileSync(process.env.GITHUB_OUTPUT, Object.entries(out).map(([k, v]) => `${k}<<END_OF_${k}\n${v}\nEND_OF_${k}\n`).join(''));
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, release ? `## ${version}\n\n${page}\n` : screensOnly ? `## New screens and words for ${version}\n\nNo app has to be built for this.\n\n${plain}\n` : `Nothing since ${last ?? 'the start'} changes anything for someone using the app, so there is no release.\n`);
}
console.log(release ? `${version}\n\n${plain}` : screensOnly ? `New screens and words for ${version}, without a new app\n\n${plain}` : `No release: nothing since ${last ?? 'the start'} calls for one.`);
