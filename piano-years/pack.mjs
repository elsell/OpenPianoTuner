// Packs the table for the app: core/crates/app/src/years/table.json, one maker to a line. `--check` says whether that file is up to date.
import { readFileSync, writeFileSync } from 'node:fs'

const here = new URL('.', import.meta.url)
const packed = new URL('../core/crates/app/src/years/table.json', here)

/** The rows of a CSV file, each with its columns by name. */
function read(name) {
  const [head, ...rows] = [...readFileSync(new URL(name, here), 'utf8').matchAll(/((?:"(?:[^"]|"")*"|[^,\n]*)(?:,|\n))+?(?<=\n)/g)].map(([line]) =>
    [...line.matchAll(/("(?:[^"]|"")*"|[^,\n]*)[,\n]/g)].map(([, cell]) => (cell.startsWith('"') ? cell.slice(1, -1).replaceAll('""', '"') : cell)),
  )
  return rows.map((cells) => Object.fromEntries(head.map((column, i) => [column, cells[i]])))
}

/** The rows that have the same key, in their order. */
function by(rows, key) {
  const groups = new Map()
  for (const r of rows) groups.set(key(r), [...(groups.get(key(r)) ?? []), r])
  return groups
}
const list = (cell) => (cell ? cell.split(';') : [])
const CHECKS = ['none', 'dated piano', 'second source', 'second source and dated piano']
const ranges = by(read('ranges.csv'), (r) => `${r.maker_id}/${r.count}`)
const counts = by(read('counts.csv').filter((c) => c.in_app === 'yes'), (c) => c.maker_id)

const makers = read('makers.csv').map((m) => ({
  id: m.maker_id,
  names: list(m.also_written),
  strict: m.other_letters !== 'ignored',
  model: list(m.model_letters),
  counts: counts.get(m.maker_id).map((c) => {
    const rows = ranges.get(`${c.maker_id}/${c.count}`)
    rows.forEach((r, i) => {
      if (i && +rows[i - 1].serial_to + 1 !== +r.serial_from) throw new Error(`${c.maker_id} ${c.count}: a gap before ${r.serial_from}`)
      if (!CHECKS.includes(r.cross_check)) throw new Error(`${c.maker_id} ${c.count}: ${r.cross_check}`)
    })
    const last = rows.at(-1)
    return {
      kind: c.kind || 'only',
      letters: /^[A-Z]+$/.test(c.letters) ? c.letters : '',
      optional: c.letters_may_be_missing === 'yes',
      // From this number on: the date in years, the doubt to either side, and how it was checked. The last one only closes the list.
      rows: [...rows.map((r) => [+r.serial_from, +r.date_from, +r.doubt_years, CHECKS.indexOf(r.cross_check)]), [+last.serial_to + 1, +last.date_to, 0, 0]],
    }
  }),
}))
const text = `[\n${makers.map((m) => JSON.stringify(m)).join(',\n')}\n]\n`

if (process.argv.includes('--check')) {
  if (readFileSync(packed, 'utf8') !== text) {
    console.error('The table in the app is older than piano-years/. Run: node piano-years/pack.mjs')
    process.exit(1)
  }
} else {
  writeFileSync(packed, text)
  console.log(`${makers.length} makers, ${makers.flatMap((m) => m.counts).length} counts, ${Math.round(text.length / 1024)} KB`)
}
