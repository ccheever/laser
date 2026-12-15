const fs = require('node:fs')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(1) * 65536
const dv = new DataView(w.memory.buffer)
const counts = {line: 0, repeat: 0}
for (const row of fs.readFileSync('oracle/vectors.txt', 'utf8').trim().split('\n')) {
  const [kind, ...fields] = row.split(' ')
  if (!(kind in counts)) continue
  const values = fields.map(BigInt)
  dv.setUint32(p, p + 16, true)
  dv.setUint32(p + 4, values.length * 8, true)
  dv.setUint32(p + 8, 42, true)
  if (kind === 'repeat') {
    values.forEach((v, i) => dv.setBigInt64(p + 16 + i * 8, v, true))
    if (w.laser_gd_replay_repeat(p, p + 8) || dv.getUint8(p + 8) !== 1) throw Error(row)
  } else {
    const [explicit, first, end, a, x, b, y, mask, left, right] = values
    dv.setUint32(p + 4, 2, true)
    const rc = w.laser_gd_absolute_edges(explicit, first, end, Number(a), x, Number(b), y, p, p + 8)
    if (rc || dv.getUint32(p + 8, true) !== Number(mask) ||
        dv.getBigInt64(p + 16, true) !== left || dv.getBigInt64(p + 24, true) !== right) throw Error(row)
  }
  counts[kind]++
}
console.log(JSON.stringify(counts))
