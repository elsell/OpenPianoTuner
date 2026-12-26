// Packs the prototype's two learned models into the compact files the crate embeds.
// usage: node convert_models.mjs <prototype src folder> [output folder]
//
// strike_trees.bin (little endian):
//   "OTT1", f64 base, u16 tree count, then per tree: u8 node count and its nodes in preorder (left child = next node).
//   node: u32 = mantissa(21 bits, offset 2^20) | decimal exponent(3) << 21 | feature(6, 63 = leaf) << 24 | missing-goes-left(1) << 30,
//   and for a split one more u8: the index of its right child. The value is mantissa / 10^exponent, which gives back
//   the exact f64 the decimal text stood for.
// strike_net.bin:
//   "OTN1", u8 name length, name, 4 x f64 bars (new key, same key, pending, locked), f64 tree weight,
//   u8 harmonic count, f64 harmonics, u8 net count, then per net the layers c1 c2 l1 red l2 out none.0 none.2, each:
//   u16 rows, u16 inputs, u8 kernel width, rows x f64 scale, rows x inputs*kernel x i8 weight, rows x f32 bias.
//   Convolution weights are reordered to [out][kernel][in], the order the picture is read in.
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';

const src = path.resolve(process.argv[2] ?? '');
const out = path.resolve(process.argv[3] ?? path.join(import.meta.dirname, '../models'));
const require = createRequire(import.meta.url);
for (const f of ['engine.js', 'model.js']) require(path.join(src, f));

const u8 = v => Buffer.from([v]);
const num = (method, bytes) => v => { const b = Buffer.alloc(bytes); b[method](v); return b; };
const u16 = num('writeUInt16LE', 2), u32 = num('writeUInt32LE', 4), f32 = num('writeFloatLE', 4), f64 = num('writeDoubleLE', 8);

function decimal(v) {
  for (let e = 0; e < 8; e++) {
    const m = Math.round(v * 10 ** e);
    if (m / 10 ** e === v && Math.abs(m) < 2 ** 20) return [m, e];
  }
  throw new Error('value does not fit: ' + v);
}

const model = globalThis.ETD.P.model;
if (model.kind !== 'gbt') throw new Error('expected boosted trees');
const trees = [Buffer.from('OTT1'), f64(model.base), u16(model.trees.length)];
for (const tree of model.trees) {
  trees.push(u8(tree.length));
  tree.forEach((node, i) => {
    const leaf = node.length === 1;
    const [m, e] = decimal(leaf ? node[0] : node[1]);
    if (!leaf && node[2] !== i + 1) throw new Error('trees must be in preorder');
    const feature = leaf ? 63 : node[0];
    trees.push(u32(m + 2 ** 20 + e * 2 ** 21 + feature * 2 ** 24 + (leaf ? 0 : node[4]) * 2 ** 30));
    if (!leaf) trees.push(u8(node[3]));
  });
}
fs.writeFileSync(path.join(out, 'strike_trees.bin'), Buffer.concat(trees));

const j = JSON.parse(fs.readFileSync(path.join(src, 'netmodel.json'), 'utf8'));
const net = [Buffer.from('OTN1'), u8(Buffer.byteLength(j.name)), Buffer.from(j.name)];
for (const bar of ['netThr', 'netThrSame', 'netPend', 'netLock']) net.push(f64(j.bars[bar]));
net.push(f64(j.wTree ?? 0.2), u8(j.H.length), ...j.H.map(f64), u8(j.nets.length));
for (const layers of j.nets) {
  for (const name of ['c1', 'c2', 'l1', 'red', 'l2', 'out', 'none.0', 'none.2']) {
    const w = layers[name + '.weight'], bias = layers[name + '.bias'];
    const [rows, inputs, width = 1] = w.shape, raw = Buffer.from(w.b, 'base64'), cols = inputs * width;
    if (raw.length !== rows * cols || w.s.length !== rows || bias.length !== rows) throw new Error('bad shape: ' + name);
    const packed = Buffer.alloc(raw.length);
    for (let r = 0; r < rows; r++) for (let i = 0; i < inputs; i++) for (let k = 0; k < width; k++) packed[r * cols + k * inputs + i] = raw[r * cols + i * width + k];
    net.push(u16(rows), u16(inputs), u8(width), ...w.s.map(f64), packed, ...bias.map(f32));
  }
}
fs.writeFileSync(path.join(out, 'strike_net.bin'), Buffer.concat(net));
for (const f of ['strike_trees.bin', 'strike_net.bin']) console.log(f, fs.statSync(path.join(out, f)).size, 'bytes');
