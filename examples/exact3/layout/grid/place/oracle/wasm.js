const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const w = new WebAssembly.Instance(mod).exports
const rows = fs.readFileSync('oracle/vectors.txt', 'utf8').trim().split('\n').filter(row => !row.startsWith('cells ') && !row.startsWith('phase '))
const ptr = w.memory.grow(1) * 65536
const view = new DataView(w.memory.buffer)
for (const row of rows) {
  const [kind, ...values] = row.split(' ')
  const args = []
  let name
  if (kind === 'repeat') {
    name = 'replay_repeat'
    view.setUint32(ptr + 4, ptr + 16, true)
    view.setUint32(ptr + 8, values.length * 8, true)
    values.forEach((value, i) => view.setBigInt64(ptr + 16 + i * 8, BigInt(value), true))
    args.push(ptr + 4)
  } else {
    if (kind !== 'line' && kind !== 'extent') throw Error(kind)
    name = kind + '_test'
    const unsigned = kind === 'line' ? [2, 4, 6, 9] : [4, 5]
    values.forEach((value, i) => args.push(unsigned.includes(i) ? Number(value) : BigInt(value)))
  }
  view.setUint32(ptr, 0, true)
  if (w['laser_gd_' + name](...args, ptr) || view.getUint8(ptr) !== 1)
    throw Error(row)
}
console.log(rows.length)
