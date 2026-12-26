// Runs the JavaScript prototype over a fixed set of sounds and writes what it answered, for tests/differential.rs.
//
//   node make_reference.mjs <prototype folder> --fixture ../tests/fixture.txt
//       the small committed set: sounds as recipes the test rebuilds itself, and answers thinned out
//   node make_reference.mjs <prototype folder> --full /tmp/dir [--recordings]
//       everything: the sounds as raw 32-bit floats, every flux frame, feature and live value. With --recordings also the
//       piano recordings in <prototype folder>/data. Those are private: keep the output out of the repository.
//
// The loop in run() feeds the prototype's Detector and Follower as its app.js does (1024-sample blocks).
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';

const args = process.argv.slice(2), root = path.resolve(args[0]), src = path.join(root, 'src');
const option = name => { const i = args.indexOf(name); return i < 0 ? null : args[i + 1]; };
const full = option('--full'), fixture = option('--fixture');
if (!full === !fixture) throw new Error('give either --full <folder> or --fixture <file>');
const require = createRequire(import.meta.url);
for (const f of ['engine.js', 'model.js', 'follow.js', 'whichpiano.js']) require(path.join(src, f));
const E = globalThis.ETD, P = E.P;
(0, eval)(fs.readFileSync(path.join(src, 'strikenet.js'), 'utf8').replace('/*KERNEL*/', fs.readFileSync(path.join(src, 'kernel.b64'), 'utf8').trim()));
const netModel = JSON.parse(fs.readFileSync(path.join(src, 'netmodel.json'), 'utf8')), net = E.net.load(netModel);
if (!net.simd) throw new Error('the kernel did not load: ' + net.why);
Object.assign(P, netModel.bars, { early: 1.0 });
// pieces of app.js, cut out by their first and last lines
const app = fs.readFileSync(path.join(src, 'app.js'), 'utf8');
const cut = (from, to) => { const a = app.indexOf(from), b = app.indexOf(to, a); if (a < 0 || b < 0) throw new Error('app.js changed: ' + from); return app.slice(a, b); };
const noiseOf = (kind, sr, seed) => new Function('Math', 'kind', 'sr', cut('function synthNoise(', 'function playNoise(') + ';return synthNoise(kind, sr)')(
  Object.create(Math, Object.fromEntries(Object.getOwnPropertyNames(Math).map(k => [k, { value: k === 'random' ? () => (seed - 0.5) / 100000 : Math[k] }]))), kind, sr);
const wave = new Function('RT', cut('const WV = {', '  function waveIn(') + cut('function waveSetF(', '  // draws the envelope') + ';return { WV, waveInit, waveFeed, waveSetF };')({ waveF: 440 });
const demoStrings = new Function('S', cut('function demoStrings(', '  function demoStrike(') + ';return demoStrings()');

const out = [], line = (...v) => out.push(v.join(' '));
const short = v => { if (Number.isInteger(v)) return String(v); const a = String(+v.toPrecision(8)), b = (+v.toPrecision(8)).toExponential(); return b.length < a.length ? b : a; };
const n = v => (v == null ? '-' : typeof v === 'number' ? (full ? String(v) : short(v)) : v);
const every = k => (full ? 1 : k);

/* ---------- tunings: how the test builds the same ones is in tests/differential.rs ---------- */
const TUNINGS = {
  equal: { a4: 440, stretch: 'none' },
  stretched: { a4: 441.5, stretch: 'medium' },
  measured: { a4: 440, stretch: 'measured' },
};
const curve = Array.from({ length: 89 }, (_, k) => 0.004 * (k - 49) ** 2 * Math.sign(k - 49)), bkey = Array.from({ length: 89 }, (_, k) => E.Bguess(k) * (1 + 0.1 * Math.sin(k)));
function useTuning(name) { P.curveCents = name === 'measured' ? curve : null; P.Bkey = name === 'measured' ? bkey : null; return TUNINGS[name]; }

/* ---------- sounds ---------- */
const RECIPES = {
  room(x, sr, seed, amp) { let s = seed; for (let i = 0; i < x.length; i++) { s = (s * 16807) % 2147483647; x[i] += (s / 2147483647 - 0.5) * amp; } },
  piano(x, sr, at, key, amp, seconds, ...strings) { mix(x, at, sr, E.synth([{ f: 440 * Math.pow(2, (key - 49) / 12), strings, amp }], sr, seconds), 1); },
  noise(x, sr, at, kind, seed, gain) { mix(x, at, sr, noiseOf(kind, sr, seed), gain); },
  // strings whose pitch moves by `rate` cents a second from `from` s on, damped after `off` s
  turn(x, sr, at, key, cents, from, rate, off, seconds) {
    const f = 440 * Math.pow(2, (key - 49 + cents / 100) / 12), B = E.Bguess(key), i0 = Math.round(at * sr), N = Math.round(seconds * sr);
    for (let k = 1; k <= 8; k++) {
      const fk = f * k * Math.sqrt(1 + B * k * k); if (fk > 8000) break;
      let ph = k;
      for (let i = 0; i < N && i0 + i < x.length; i++) {
        const t = i / sr, g = Math.max(0, t - from) * rate;
        ph += 2 * Math.PI * fk * Math.pow(2, g / 1200) / sr;
        x[i0 + i] += 0.2 / k * Math.exp(-t * (0.4 + 0.1 * k)) * (1 - Math.exp(-t / 0.001)) * (t > off ? Math.exp(-(t - off) / 0.03) : 1) * Math.sin(ph);
      }
    }
  },
};
function mix(x, at, sr, y, gain) { const i0 = Math.round(at * sr); for (let i = 0; i < y.length && i0 + i < x.length; i++) x[i0 + i] += y[i] * gain; }

/* ---------- one stream through detector, judge, follower and needle ---------- */
function run(x, sr, o) {
  const T = useTuning(o.tuning), ev = [], fol = [], needles = [], strikes = [], sustained = [], onsets = [], flux = [];
  let queue = [], recent = o.recent || 0, last = null, rising = null, until = 0, next = 0; const settled = new Map();
  const det = new E.Detector(sr, (seg, info) => queue.push({ seg, info }));
  det.post = o.seconds || 0;
  const F = new E.Follower(sr, det, e => fol.push(e)); let started = [];
  det.onOnset = pk => started.push(pk);
  det.onFrame = (f, thr) => flux.push([f, thr]);
  const level = (at, a, b) => { const s = det.get(at + Math.round(a * sr), at + Math.round(b * sr)); let e = 0; for (const v of s) e += v * v; return 10 * Math.log10(e / Math.max(1, s.length) + 1e-20); };
  const take = () => {
    for (const pk of started) {
      onsets.push([pk.at, pk.flux]); last = pk.at; F.onset(pk.at, pk.flux); until = det.pos + Math.round(3.5 * sr);
      if (!(pk.flux < P.endFlux)) rising = { at: pk.at, pre: level(pk.at, -0.12, -0.02) };
    }
    started = [];
  };
  const judge = () => {
    for (const { seg, info } of queue) {
      const key = info.stage === 'final' ? settled.get(info.onset) : undefined; settled.delete(info.onset);
      if (o.model === 'net') info.net = { z: E.net.strike(net, seg, sr, info, { a4: T.a4, stretch: T.stretch, made: o.made }).z };
      const r = E.analyzeStrike(seg, sr, info, key ? { ...T, lock: key } : { ...T, lock: o.lock || 0, recentNote: recent });
      strikes.push({ info, r, len: seg.length });
      if (r.ok && !key) {
        recent = r.note; if (info.stage === 'early') settled.set(info.onset, r.note);
        if (o.follow) { if (F.t && F.t.note === r.note && F.t.k === r.k) F.reref(r.fk, r.cents); else F.set({ note: r.note, k: r.k, fk: r.fk, c0: r.cents, B: (P.Bkey && P.Bkey[r.note]) || 0, on: info.onset }); }
      }
      if ((r.ok || info.stage === 'final') && last === info.onset) until = 0;
    }
    queue = [];
  };
  // liveTick of app.js: the pitch of the last 8192 samples, ten times a second
  const needle = () => {
    if (F.t || det.pos >= until || det.pos < next) return;
    next = det.pos + Math.round(0.1 * sr);
    const buf = det.get(det.pos - 8192, det.pos), fr = E.liveFrame(buf, sr); if (!fr || !(fr.q >= 0.8)) return;
    const cur = o.lock || recent; let m = 0;
    if (cur) for (const q of [1, 2, 3, 0.5, 1 / 3]) if (Math.abs(E.cents(fr.f, q * E.target(cur, T.a4, T.stretch))) < 60) { m = q; break; }
    if (o.lock && !m) return;
    const key = m ? cur : E.nearestKey(fr.f, T.a4); if (!(key >= 1 && key <= 88)) return;
    const fund = m ? fr.f / m : fr.f, tg = E.target(key, T.a4, T.stretch), k = E.measurePartial(key), Bn = (P.Bkey && P.Bkey[key]) || 0;
    const rk = T.stretch === 'measured' ? k * Math.sqrt(1 + Bn * k * k) : k, c = E.cents(E.peakSearch(E.windowed(buf, 0, buf.length), sr, rk * (o.lock ? tg : fund), 50).f, rk * tg);
    needles.push([det.pos, fr.f, fr.q, fr.rms, key, Math.abs(c) > 60 ? null : c]);
  };
  for (let i = 0; i < x.length; i += 1024) {
    det.push(x.subarray(i, Math.min(x.length, i + 1024))); take();
    if (i + 1024 > x.length) break;
    F.step();
    if (rising && det.pos >= rising.at + Math.round(0.12 * sr)) { if (level(rising.at, 0.04, 0.12) - rising.pre >= 4) sustained.push(rising.at); rising = null; }
    judge(); needle();
  }
  det.flush(); take(); judge();

  line('count', flux.length, onsets.length, sustained.length, strikes.length, fol.length, needles.length);
  flux.forEach((f, i) => { if (i % every(120) === 0) line('frame', i, n(f[0]), n(f[1])); });
  onsets.forEach((q, i) => { if (i % every(3) === 0) line('onset', i, q[0], n(q[1])); });
  sustained.forEach((q, i) => line('sustained', i, q));
  strikes.forEach(({ info, r, len }, i) => {
    line('strike', i, info.stage, info.onset, len, n(info.nextOnset), n(info.beatEnd), n(info.flux), info.busy);
    line('reasons', i, r.reasons.join(';').replaceAll(' ', '_') || '-');
    if (!r.why) return;
    const p = r.why.cands.find(c => c.chosen).p;
    line('judged', i, E.noteName(r.note), n(p), n(r.why.bar), r.net ? 'net' : 'trees', n(r.sal), n(r.rise), n(r.feat[5]), r.early, r.late, n(r.decay), n(r.drift), r.why.n0, r.why.pts.length, n(r.why.cands.length));
    if (i % every(4) === 0) line('candidates', i, ...r.why.cands.slice(0, full ? 99 : 3).map(c => [c.note, n(c.p), n(c.sal), c.chosen ? '-' : c.gates.length].join(':')));
    // (the prototype overwrites the chosen key's failed rules with the final reasons, so those are not compared)
    if (full) line('features', i, ...r.feat);
    if (r.ok) line('read', i, n(r.freq), r.k, n(r.fk), n(r.cents), n(r.centsSigma), n(r.target), n(r.depth), n(r.rate), r.kB, n(r.frac), n(r.spreadCents), n(r.beatDur), n(r.dur), n(r.score));
  });
  fol.forEach((e, i) => {
    if (e.kind === 'live' && !e.restore && i % every(45)) return;
    if (e.kind === 'skip') line('follow', i, 'skip', e.onset, e.why.replace(/[^a-z ]/gi, '').trim().split(/ +/)[0]);
    else if (e.kind === 'live') line('follow', i, ...(e.restore ? ['back', n(e.cents), e.why || 'sound'] : ['live', e.pos, n(e.cents), n(e.raw), n(e.sigma), n(e.wob), n(e.snr), n(e.f), n(e.win)]));
    else line('follow', i, e.kind, e.onset, n(e.cents), n(e.sigma), n(e.wob), n(e.lat));
  });
  needles.forEach((v, i) => { if (i % every(7) === 0) line('needle', i, ...v.map(n)); });
}

let cases = 0;
const only = option('--only');
function stream(name, sr, seconds, layers, o = {}) {
  if (only && !name.startsWith(only)) return null;
  o = { tuning: 'equal', model: 'trees', follow: true, ...o };
  const x = new Float32Array(Math.round(seconds * sr));
  for (const [kind, ...v] of layers) RECIPES[kind](x, sr, ...v);
  heard(name, sr, x, layers.map(l => l.join(' ')), o);
  return x;
}
function heard(name, sr, x, layers, o) {
  line('case', name, sr, x.length); cases++;
  if (full) fs.writeFileSync(path.join(full, name + '.f32'), Buffer.from(x.buffer, x.byteOffset, x.byteLength));
  for (const l of layers) line('sound', l);
  line('settings', o.tuning, o.model, o.lock || 0, o.recent || 0, o.follow ? 1 : 0, o.made ? 1 : 0, o.seconds || 2.6);
  run(x, sr, o);
  line('end');
}

if (full) fs.mkdirSync(full, { recursive: true });
const rate = k => (k % 2 ? 48000 : 44100);
// every key, single strings to wide unisons, up to 20 cents off, soft to loud
for (let k = 1; k <= 88; k++) {
  const off = ((k * 37) % 41) - 20, spread = [0, 0.6, 1.5, 3][k % 4];
  const strings = demoStrings({ demo: { strings: 1 + (k % 3), off, spread } });
  stream('key' + k, rate(k), full ? 4 : 3.1, [['room', 100 + k, 3e-4], ['piano', 0.45, k, [0.25, 0.1, 0.04][k % 3], 3.2, ...strings]]);
}
for (let k = 2; k <= 88; k += full ? 2 : 9) {
  const layers = [['room', 7 * k, 1e-3], ['piano', 0.45, k, 0.2, 3.2, 3, 3.8]];
  stream('net' + k, rate(k / 2), 3.1, layers, { model: 'net' });
  stream('net-made' + k, rate(k / 2), 3.1, layers, { model: 'net', made: true, tuning: 'stretched' });
  stream('measured' + k, rate(k / 2), 3.1, layers, { tuning: 'measured', lock: k, seconds: 1.7 });
  stream('stretched' + k, rate(k / 2 + 1), 3.1, layers, { tuning: 'stretched', recent: k, follow: false });
}
for (const [i, kind] of ['hum', 'whistle', 'knock', 'voice'].entries()) for (const model of ['trees', 'net']) {
  stream(kind + '-' + model, rate(i), 3.4, [['room', 5 + i, 5e-4], ['noise', 0.4, kind, 11 + 500 * i, 1]], { model });
  stream(kind + '-over-' + model, rate(i + 1), 4, [['room', 5 + i, 5e-4], ['piano', 0.5, 28 + 9 * i, 0.12, 3.2, 0, 1], ['noise', 0.35 + 0.3 * i, kind, 77 + i, 0.6]], { model });
}
stream('silence', 48000, 2, []);
stream('hiss', 44100, 4, [['room', 3, 0.05]]);
// a tech at work: the same key struck again while its pin turns, other keys and knocks in between, the key let go
for (const k of full ? [5, 13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83] : [5, 27, 41, 55, 69]) {
  const at = k * 0.013;
  stream('pin' + k, rate(k), 11, [['room', k, 2e-4], ['turn', 0.5 + at, k, -14, 1.2, 4, 9, 2.6], ['turn', 3.1 + at, k, -8, 0.4, 3, 9, 2.4], ['noise', 4.4, 'knock', 9, 0.3],
    ['turn', 5.5 + at, k, 0, 9, 0, 1.4, 2], ['turn', 7.2, k <= 76 ? k + 12 : k - 12, 0, 9, 0, 0.5, 0.8], ['turn', 8.2 + at, k, 1, 9, 0, 9, 2.6], ['turn', 8.2 + at, k, 5, 9, 0, 9, 2.6]]);
}

/* ---------- parts used on their own ---------- */
{
  const sr = 48000, x = stream('wave', sr, 5, [['room', 21, 1e-3], ['piano', 0.5, 40, 0.2, 3.2, 0, 4]], { follow: false });
  if (x) {
    const show = tag => { const N = wave.WV.N; for (let j = 0; j < N; j += every(15)) { const i = (wave.WV.col + j) % N; line('wave', tag, j, n(wave.WV.mn[i]), n(wave.WV.mx[i])); } };
    wave.waveInit(sr); wave.waveSetF(262); wave.waveFeed(x.subarray(0, 100000), true); wave.waveFeed(x.subarray(100000), true); show(262);
    wave.waveSetF(1311.5); show(1311.5);
  }
}
const T = useTuning('stretched');
for (const k of [30, 45, 60]) for (const [i, q] of E.checkSuggestions(k, T.a4, T.stretch, null).entries()) {
  const sr = 44100, off = i % 2 ? 0 : 3, x = new Float32Array(3 * sr), f = j => E.target(j, T.a4, T.stretch) / Math.pow(2, (j - 49) / 12) / 440;
  const cents = [q.lower, q.upper].map(j => 1200 * Math.log2(f(j)) + (j === k ? off : 0));
  RECIPES.piano(x, sr, 0.3, q.lower, 0.2, 2.8, cents[0]); RECIPES.piano(x, sr, 0.3, q.upper, 0.2, 2.8, cents[1]);
  const r = E.analyzeCheck(x, sr, { preRoll: Math.round(0.35 * sr) }, q);
  line('check', q.lower, q.upper, n(q.expect), q.wide ? 1 : 0, n(q.fc), n(cents[0]), n(cents[1]), n(r.measured), n(r.depth), n(r.frac), r.good ? 'right' : /couldn/.test(r.verdict) ? 'unheard' : /slow to/.test(r.verdict) ? 'slow' : /^Beating faster/.test(r.verdict) ? 'faster' : 'slower', /be sharp \(or/.test(r.verdict) ? 1 : 0, r.slow ? 1 : 0, n(r.dur));
}
{ // strings of three pianos: A over two visits, one of them raised in pitch; B is another model; C is A's model
  let seed = 4711; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647 - 0.5;
  const trim = v => +v.toPrecision(8); // so that the numbers written are the numbers used
  const make = (visitId, id, spread, count, raise) => Array.from({ length: count }, (_, i) => {
    const note = 4 + Math.floor((i * 80) / count), own = Math.sin(note * (1 + id) * 1.7) * spread;
    return { visitId, note, r: { B: trim(E.Bguess(note) * Math.exp(own + 0.03 * rnd()) / raise ** 2), freq: trim(440 * Math.pow(2, (note - 49) / 12) * raise), nParts: 3 + (i % 5), lnSig: i % 4 ? trim(0.02 + 0.03 * Math.abs(rnd())) : 0 } };
  });
  const A1 = make(1, 0, 0.3, 40, 1), A2 = make(2, 0, 0.3, 30, 1.01), B = make(3, 1, 0.3, 25, 1), C = make(4, 0, 0.36, 25, 1);
  const sets = { today: make(9, 0, 0.3, 14, 0.99), A: A1.concat(A2), AB: A1.concat(B), B, C, other: make(9, 2, 0.4, 12, 1), few: make(9, 1, 0.3, 4, 1) };
  for (const [name, L] of Object.entries(sets)) for (const s of L) line('string', name, s.visitId, s.note, n(s.r.B), n(s.r.freq), s.r.nParts, n(s.r.lnSig));
  for (const now of ['today', 'other', 'few', 'B']) for (const before of ['A', 'AB', 'B', 'C']) {
    const j = E.whichPiano.judge(sets[now], sets[before]);
    line('piano', now, before, j.kind || 'fits', n(j.llr), j.n, j.odd, j.oddVisits.join(',') || '-');
  }
  for (const now of ['today', 'other', 'B']) line('named', now, E.whichPiano.name(sets[now], ['A', 'B', 'C'].map(id => ({ id, strikes: sets[id] }))) || '-');
}

/* ---------- private recordings, never for the fixture ---------- */
if (full && args.includes('--recordings')) {
  const pcm = b64 => { const b = Buffer.from(b64, 'base64'); return Float32Array.from({ length: b.length >> 1 }, (_, i) => b.readInt16LE(2 * i) / 32768); };
  const data = path.join(root, 'data'), files = d => fs.readdirSync(path.join(data, d)).filter(f => f.endsWith('.json')).map(f => JSON.parse(fs.readFileSync(path.join(data, d, f), 'utf8')));
  const both = (name, sr, x, o) => { for (const model of ['trees', 'net']) heard(name + '-' + model, sr, x, [], { tuning: 'equal', model, follow: true, ...o }); };
  for (const d of fs.readdirSync(data)) for (const j of files(d)) {
    if (j.format === 'etd-capture') {
      const parts = Map.groupBy(j.chunks, c => c.part);
      for (const [part, chunks] of parts) {
        chunks.sort((a, b) => a.start - b.start); const from = chunks[0].start, last = chunks.at(-1), x = new Float32Array(last.start + last.n - from);
        for (const c of chunks) x.set(pcm(c.pcm), c.start - from);
        both('rec-' + part + (j.file || ''), j.sampleRate, x);
      }
    } else for (const s of j.strikes) if (s.clip) { // quiet hiss around each clip, as in the prototype's replay test
      const sr = s.clipSr || 24000, clip = pcm(s.clip), pad = Math.round(0.4 * sr), x = new Float32Array(pad + clip.length + Math.round(0.3 * sr));
      RECIPES.room(x, sr, 12345, 2e-4); clip.forEach((v, i) => { x[pad + i] += v; });
      both('rec-clip-' + s.id, sr, x);
    }
  }
}

fs.writeFileSync(full ? path.join(full, 'cases.txt') : fixture, out.join('\n') + '\n');
console.log(cases, 'streams,', out.length, 'lines');
