// Runs the JavaScript prototype's tuning methods on made-up pianos and writes what they answered, for tests/differential.rs.
//
//   node make_reference.mjs <prototype folder> ../tests/fixture.txt
//       the small committed set, made of nothing but the recipes below
//   node make_reference.mjs <prototype folder> /tmp/full.txt --full [--recordings]
//       many more pianos. With --recordings also the strikes in <prototype folder>/data. Those are private: keep the output
//       out of the repository.
//
// One line per question, fields split by |, the last one the answer. Inputs are rounded before the prototype sees them.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';

const [root, target, ...flags] = process.argv.slice(2), src = path.resolve(root, 'src'), full = flags.includes('--full');
const require = createRequire(import.meta.url);
for (const f of ['engine.js', 'model.js', 'inharm.js', 'octave.js', 'methods.js', 'lasttune.js']) require(path.join(src, f));
const E = globalThis.ETD, I = E.inharm, X = E.methods;
const app = fs.readFileSync(path.join(src, 'app.js'), 'utf8');
const cut = (from, to) => { const a = app.indexOf(from), b = app.indexOf(to, a); if (a < 0 || b < 0) throw new Error('app.js changed: ' + from); return app.slice(a, b); };
const curveCtx = new Function('X', 'I', cut('function median(a)', '\n  }') + '\n  }\n' + cut('function curveCtx(', '  /* ---------------- Saving strikes') + ';return curveCtx')(X, I);

const out = [], line = (...f) => out.push(f.map(v => (Array.isArray(v) ? v.join(' ') : v)).join('|'));
const digits = full ? 12 : 7;
const fix = v => { const s = v.toFixed(digits).replace(/\.?0+$/, ''); return s === '-0' ? '0' : s; };
const sig = (v, n = 11) => String(+v.toPrecision(full ? 16 : n));
const all = a => a.slice(1, 89).map(fix);
const rng = seed => { let s = seed; const u = () => ((s = (s * 16807) % 2147483647) / 2147483647); u(); u(); u();
  return { u, n: () => Math.sqrt(-2 * Math.log(u())) * Math.cos(2 * Math.PI * u()) }; };

/* ---------- made-up pianos: strings of their own stiffness, partials with reading errors and a few false ones ---------- */
function madeUp(seed, { keys, strikes, plain, shift }) {
  const R = rng(seed), list = [];
  for (const n of keys) {
    const B = I.modelB(n, Object.assign({}, I.PRIOR, { c: shift, d: 0.4, mb: plain })) * Math.exp(0.1 * R.n());
    for (let q = 0; q < strikes; q++) {
      const f0 = 440 * Math.pow(2, (n - 49) / 12 + (0.002 * (n - 49) + R.n()) / 1200), parts = [], K = n < 40 ? 13 : n < 60 ? 8 : n < 76 ? 5 : 3;
      for (let k = 1; k <= K; k++) { if (n < 20 && k === 1 || k > 1 && R.u() < 0.08) continue; const wild = R.u() < 0.03 ? 12 * R.n() : 0;
        parts.push([k, +(k * f0 * Math.sqrt(1 + B * k * k) * Math.pow(2, (0.25 * R.n() + wild) / 1200)).toFixed(3), +(-20 - 3 * k + 5 * R.n()).toFixed(1), 0, 1]); }
      const top = n >= 64 && R.u() < 0.8 ? { B: +(B * Math.exp(0.05 * R.n())).toPrecision(8), np: R.u() < 0.3 ? 2 : 3 } : null;
      list.push({ note: n, parts, top, r: { B: +(B * Math.exp(0.1 * R.n())).toPrecision(8), lnSig: +(0.02 + 0.2 * R.u()).toFixed(4), nParts: parts.length } });
    }
  }
  return list;
}
const range = (a, b, s = 1) => { const o = []; for (let n = a; n <= b; n += s) o.push(n); return o; };

function piano(name, strikes, plain, methods) {
  line('piano', name, plain || 0);
  for (const s of strikes) line('strike', [s.note, s.r.B, s.r.lnSig, s.r.nParts, s.top ? s.top.B : 0, s.top ? s.top.np : 0], (s.parts || []).map(p => [p[0], p[1], p[2]].join(' ')).join(' '));
  const opt = plain ? { mb: plain } : null, M = {};
  for (const f of X.STRING) { const m = X.measure(strikes, f.id, s => s.top); line('measure', f.id, m.map(o => [o.n, sig(o.B), sig(o.lnSig, 8), sig(o.sig, 8), sig(o.err, 8), o.count].join(' ')).join(' ')); M[f.id] = m; }
  for (const [f, k] of [['robust', 'rigaud'], ['robust', 'section'], ['robust', 'doubling'], ['long', 'section'], ['pairs', 'rigaud'], ['lad', 'rigaud']]) {
    const m = X.KEYB.find(q => q.id === k).fit(M[f], opt), B = range(1, 88).map(n => sig(I.modelB(n, m), full ? 16 : 10)); line('model', f, k, [m.mb || 0, sig(m.d || 0, 8), m.nMeas], full || f === 'robust' ? B : B.filter((_, i) => i % 6 === 0));
    if (m.skipSd) line('unsure', f, m.skipSd.slice(1).map(v => sig(v, 9)));
    if (f !== 'robust') continue;
    for (const id of methods) { if (id === 'entropy' && k === 'doubling') continue; for (const a4 of id === 'iw' ? [440, 441.5] : [440]) { const ctx = curveCtx(id, strikes, m), c = X.curve(id, a4, m, ctx); line('curve', k, id, a4, fix(c.evened || 0), all(c.cents)); last = c; } }
  }
}
let last = null;

/* ---------- sounds: strings given by key, cents, B, loudness and when they are struck ---------- */
function sound(seconds, sr, strings) {
  const x = new Float32Array(Math.round(seconds * sr)); let s = 11;
  for (let i = 0; i < x.length; i++) { s = (s * 16807) % 2147483647; x[i] = (s / 2147483647 - 0.5) * 0.0004; }
  for (const [n, c, B, amp, at] of strings) { const f0 = 440 * Math.pow(2, (n - 49 + c / 100) / 12), i0 = Math.round(at * sr), tau = 4 * Math.pow(2, -(n - 1) / 24);
    for (let k = 1; k <= 30; k++) { const f = k * f0 * Math.sqrt(1 + B * k * k); if (f > Math.min(12000, 0.45 * sr)) break;
      const a = amp / Math.pow(k, 0.9), w = 2 * Math.PI * f / sr, d = 1 / (sr * tau / (1 + 0.12 * k));
      for (let i = i0; i < x.length; i++) { const j = i - i0; x[i] += a * Math.exp(-j * d) * Math.min(1, j / (0.001 * sr)) * Math.sin(w * j + k); } } }
  return x;
}
const B0 = n => +I.modelB(n).toPrecision(6);
function single(sr, n, cents, factor) {
  const B = +(B0(n) * factor).toPrecision(6), strings = [[n, cents, B, 0.2, 0.1], [n, cents + 0.7, B, 0.12, 0.1]], x = sound(1.7, sr, strings), on = Math.round(0.1 * sr), f = +(440 * Math.pow(2, (n - 49 + cents / 100) / 12)).toFixed(4);
  const r = I.measureInharm(x, sr, on, n, { f0: f }), t = I.measureTop(x, sr, on, n, f, null);
  line('partials', [1.7, sr, on, n, f], strings.flat(), [r.f0, r.B, r.lnSig].map(v => sig(v, 12)).concat(r.used, r.parts.map(p => [p.k, sig(p.f, 12), sig(p.db, 8), p.used ? 1 : 0].join(' '))), t ? [sig(t.B, 12), t.np] : 'none');
}
function octave(sr, strings, heard, end) {
  const x = sound(2.3, sr, strings), on = Math.round(0.1 * sr), s0 = strings.find(s => s[0] === heard) || strings[0], f = +(440 * Math.pow(2, (heard - 49 + s0[1] / 100) / 12)).toFixed(4), debug = [];
  const o = E.analyzeOctave(x, sr, { preRoll: on, beatEnd: end || null }, { single: { note: heard, freq: f }, debug });
  // the same numbers before the prototype rounds them
  const b = debug.find(d => o && d.n === o.lower);
  line('octave', [2.3, sr, on, heard, f, end || 0], strings.flat(), o ? [o.lower, sig(b.p, 9), sig(b.lo.fit.B), sig(b.up.fit.B), sig(1200 * Math.log2(b.up.fit.f0 * Math.sqrt(1 + b.up.fit.B) / (2 * b.lo.fit.f0 * Math.sqrt(1 + b.lo.fit.B))), 9), o.widthSigma, o.nLowerOdd, o.nUpper,
    o.expect['2:1'], o.expect['4:2'], o.expect['6:3'], o.pairs.map(p => [p.type, p.fl, p.fu, p.beat, p.sigma, p.src].join(' ')).join(' ')] : 'none', o ? o.verdict : '');
}

/* ---------- a tuning, some years on ---------- */
function drifted(seed, { temper, stretch, air, scatter, keys, level }) {
  const R = rng(seed), c = temper === 'mean6' ? E.lastTuning.CAND.find(q => q.id === 'mean6').c : X.TEMPER.find(q => q.id === temper).c, S = X.curve('iw', 440, I.PRIOR).p1, slip = range(0, 11).map(() => 0.8 * R.n());
  return keys.map(n => { const wild = R.u() < 0.03 ? 12 * R.n() : 0; return { n, y: +(level + stretch * S[n] + c[(n - 1) % 12] + slip[(n - 1) % 12] + air * E.lastTuning.air(n, 27) + 0.03 * (n - 44) + scatter * R.n() + wild).toFixed(3), sigma: +(0.3 + R.u()).toFixed(2) }; });
}
function past(keys) {
  const o = E.lastTuning.analyse(keys, { mb: 27, stretch: X.curve('iw', 440, I.PRIOR).p1 });
  line('past', keys.map(k => [k.n, k.y, k.sigma].join(' ')).join(' '), !o.ok ? 'none' : [sig(o.scatter), sig(o.level), sig(o.now), sig(o.a4[0]), sig(o.a4[1]), sig(o.pFamily, 9), sig(o.pPlain, 9), sig(o.air.c, 9), sig(o.air.sd, 9)],
    !o.ok ? '' : [o.family || '-', o.likely || '-', o.stretch || '-', o.airSays || '-', o.ruledOut.join(',') || '-'], !o.ok ? '' : ['equal', 'mild', 'strong', 'meantone', 'other'].map(f => sig(o.families[f] || 0, 9)), !o.ok ? '' : o.temperaments.slice(0, 3).map(t => [t.id, sig(t.p, 9)].join(' ')).join(' '), !o.ok ? '' : o.moved.map(m => [m.n, sig(m.c, 9), sig(m.z, 9)].join(' ')).join(' '));
}

/* ---------- the questions ---------- */
const M8 = X.CURVES.map(c => c.id);
piano('nothing measured', [], 0, M8);
piano('full sweep', madeUp(3, { keys: range(1, 88), strikes: 1, plain: 27, shift: 0.1 }), 0, M8);
piano('small upright', madeUp(4, { keys: range(2, 88, 5), strikes: 3, plain: 31, shift: 1.1 }), 31, M8.filter(m => full || m !== 'entropy'));
piano('six keys', madeUp(5, { keys: [13, 25, 37, 49, 61, 73], strikes: 1, plain: 27, shift: 0.5 }), 0, ['blend', 'reyburn']);
const orderCurve = last;
for (const t of X.TEMPER) line('temper', t.id, all(X.temper(orderCurve, t.id).cents).filter((_, i) => full || i < 13));
for (const o of X.ORDERS) if (o.steps) line('order', o.id, 31, o.steps({ mb: 31 }).map(s => [s.n, s.chk.length, s.chk.map(q => (q.less ? [q.less, q.mid, q.more] : [q.mid]).map(z => [z.lo, z.hi, z.a, z.b, sig(X.beats(orderCurve, z.lo, z.hi, z.a, z.b), 9)].join(' ')).join(' ')).join(' ; ')].join(' ').trim()).join(','));
for (const [seed, gaps, mb] of [[1, 0, 0], [2, 0.7, 31], [3, 0.3, 24]]) { const R = rng(seed), level = -25 * R.u() * seed, d = [null]; for (let n = 1; n <= 88; n++) d[n] = R.u() < gaps ? null : +(level + 6 * R.n()).toFixed(2);
  const done = [false]; for (let n = 1; n <= 88; n++) done[n] = R.u() < 0.2 * (seed - 1);
  for (const r of X.RAISE) for (const kind of r.id === 'matrix' ? ['grand', 'upright'] : ['grand']) for (const cap of ['usual', 'gentle']) { const v = X.raise(r.id, d, { mb: mb || undefined, kind, cap, done }); if (v) line('raise', r.id, [mb, kind, cap], d.slice(1).map(q => (q == null ? '-' : q)), done.slice(1).map(q => +q).join(''), sig(v.median), v.capped.slice(1).map(q => +q).join(''), all(v.over)); } }
for (const [sr, n, c, f] of [[48000, 3, -12, 1], [44100, 15, 5, 1.3], [48000, 28, 2, 0.8], [48000, 40, -30, 1], [44100, 52, 8, 1.2], [48000, 64, 0, 0.7], [48000, 70, 3, 1.1], [44100, 77, -4, 0.9], [48000, 84, 12, 1]]) single(sr, n, c, f);
const oct = (n, c, w, fu = 1, amp = 0.15, late = 0) => [[n, c, B0(n), 0.2, 0.1], [n + 12, c + w, +(B0(n + 12) * fu).toPrecision(6), amp, +(0.1 + late).toFixed(3)]];
for (const [n, c, w, fu, amp, late] of [[8, 0, 2], [16, -8, 5], [22, 3, 0], [27, 0, 8], [34, 2, 1.5], [37, -20, 3], [42, 0, -4, 1.1, 0.2, 0.02], [49, 5, 2, 0.9, 0.1], [54, 0, 6], [61, 0, 3], [66, -3, 1], [72, 0, 5]]) { octave(48000, oct(n, c, w, fu, amp, late), n); if (n % 3 === 0) octave(44100, oct(n, c, w, fu, amp), n + 12, n % 2 ? 60000 : 0); }
for (const n of [15, 30, 45, 60]) { octave(48000, [[n, 0, B0(n), 0.2, 0.1], [n, 1.5, B0(n), 0.1, 0.1]], n); octave(48000, [[n, 0, B0(n), 0.2, 0.1], [n + 24, 3, B0(n + 24), 0.15, 0.1]], n); octave(48000, [[n, 0, B0(n), 0.2, 0.1], [n + 7, 0, B0(n + 7), 0.15, 0.1]], n); }
past(drifted(1, { temper: 'equal', stretch: 1, air: 0, scatter: 2, keys: range(1, 88), level: -8 }));
past(drifted(2, { temper: 'young1', stretch: 1.2, air: 9, scatter: 1.2, keys: range(1, 88), level: 3 }));
past(drifted(3, { temper: 'mean4', stretch: 0, air: -7, scatter: 2.5, keys: range(4, 85), level: -30 }));
past(drifted(4, { temper: 'mean6', stretch: 0.8, air: 2, scatter: 1.5, keys: range(1, 88, 2), level: 0 }));
past(drifted(5, { temper: 'werck3', stretch: 0, air: 0, scatter: 13, keys: range(1, 88), level: 10 }));
past(drifted(6, { temper: 'equal', stretch: 1, air: 0, scatter: 2, keys: range(1, 30), level: 0 }));

if (full) {
  for (let s = 20; s < 60; s++) { const R = rng(s), step = 1 + Math.floor(5 * R.u()); piano('made up ' + s, madeUp(s, { keys: range(1 + Math.floor(3 * R.u()), 88, step), strikes: 1 + Math.floor(3 * R.u()), plain: 22 + Math.floor(12 * R.u()), shift: 1.2 * R.u() }), R.u() < 0.4 ? 28 : 0, s % 8 ? M8.filter(m => m !== 'entropy') : M8); }
  for (let s = 100; s < 160; s++) { const R = rng(s), n = 1 + Math.floor(76 * R.u()); octave(48000, oct(n, 20 * R.n() | 0, +(4 * R.n()).toFixed(2), +(1 + 0.2 * R.n()).toFixed(2), 0.15, 0), R.u() < 0.2 ? n + 12 : n); single(48000, 1 + Math.floor(88 * R.u()), 5, 1); }
  const T = X.TEMPER.map(t => t.id).concat('mean6');
  for (let s = 200; s < 230; s++) { const R = rng(s); past(drifted(s, { temper: T[s % 13], stretch: [0, 0.6, 1, 1.3][s % 4], air: 8 * R.n(), scatter: 1 + 5 * R.u(), keys: range(1, 88, s % 5 ? 1 : 2), level: 15 * R.n() })); }
}
if (flags.includes('--recordings')) { if (!full) throw new Error('recordings are private: only with --full'); recordings(path.resolve(root, 'data')); }
function recordings(dir) {
  const files = [], walk = d => { for (const f of fs.readdirSync(d, { withFileTypes: true })) f.isDirectory() ? walk(path.join(d, f.name)) : f.name.endsWith('.json') && files.push(path.join(d, f.name)); }; walk(dir);
  const strikes = []; for (const f of files) { let J; try { J = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { continue; } if (Array.isArray(J.strikes)) strikes.push(...J.strikes.filter(s => s && s.r)); }
  const seen = new Set(), list = strikes.filter(s => !seen.has(s.id) && seen.add(s.id)).map(s => ({ note: s.note, parts: s.parts, top: null, r: { B: s.r.B || 0, lnSig: s.r.lnSig || 0, nParts: s.r.nParts || 0, freq: s.r.freq, centsSigma: s.r.centsSigma } })); console.error(files.length + ' files, ' + list.length + ' strikes');
  if (!list.length) return; piano('recorded', list, 0, M8);
  const M = I.fitPiano(X.measure(list, 'robust')), by = new Map(); for (const s of list) if (!by.has(s.note) && s.r.freq > 0) by.set(s.note, s);
  past([...by].map(([n, s]) => ({ n, y: +(1200 * Math.log2(s.r.freq / (440 * Math.pow(2, (n - 49) / 12))) + 600 * Math.log2(1 + I.modelB(n, M))).toFixed(3), sigma: +(s.r.centsSigma || 0.5).toFixed(3) })));
}
fs.writeFileSync(target, out.join('\n') + '\n');
console.error(out.length + ' lines, ' + Math.round(fs.statSync(target).size / 1024) + ' KB');
