const fs = require('node:fs')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(1) * 65536
const buf = new Uint8Array(w.memory.buffer)
const view = new DataView(buf.buffer)
let count = 0
for (const row of fs.readFileSync('oracle/vectors.tsv', 'utf8').split('\n')) {
  const [op, name, expected] = row.split('\t')
  if (op !== 'valid') continue
  const bytes = Buffer.from(name, 'hex')
  buf.set(bytes, p + 16)
  view.setUint32(p, p + 16, true)
  view.setUint32(p + 4, bytes.length, true)
  buf[p + 8] = 42
  if (w.laser_gd_valid_name(p, p + 8) || buf[p + 8] !== Number(expected === 'true')) {
    throw Error(row)
  }
  count++
}
if (!count) throw Error('Missing Rust identifiers')
console.log(count)
