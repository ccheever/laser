const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const w = new WebAssembly.Instance(mod).exports
const rows = fs.readFileSync('oracle/vectors.txt', 'utf8').trim().split('\n')
  .filter(row => row.startsWith('phase ') || row.startsWith('cells '))
const bytes = Math.max(...rows.map(row => row.split(' ').length)) * 8 + 16
const ptr = w.memory.grow(Math.ceil(bytes / 65536)) * 65536
for (const row of rows) {
  const [kind, ...values] = row.split(' ')
  const view = new DataView(w.memory.buffer)
  view.setUint32(ptr, 0, true)
  view.setUint32(ptr + 4, ptr + 16, true)
  view.setUint32(ptr + 8, values.length * 8, true)
  values.forEach((v, i) => view.setBigInt64(ptr + 16 + i * 8, BigInt(v), true))
  const fn = kind === 'phase' ? w.laser_gd_phase_replay : w.laser_gd_cell_replay
  if (fn(ptr + 4, ptr) || new DataView(w.memory.buffer).getUint8(ptr) !== 1)
    throw Error(row)
}
console.log(rows.length)
