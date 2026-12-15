const fs = require('node:fs')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(1) * 65536
const view = new DataView(w.memory.buffer)
let count = 0
function check(name, args, expected) {
  view.setUint32(p, 0xeeeeeeee, true)
  if (w['laser_gd_' + name](...args, p) || view.getUint32(p, true) !== expected)
    throw Error([name, ...args, expected])
  count++
}
for (const row of fs.readFileSync(require('node:path').join(__dirname, 'vectors.tsv'), 'utf8').trim().split('\n')) {
  const [op, ...args] = row.split('\t')
  const expected = args.pop()
  if (op === 'alignment') {
    for (const [i, x] of Buffer.from(expected, 'hex').entries()) {
      check('alignment_bits', [...args.map(Number), Math.floor(i/20), Math.floor(i/10)%2,
            Math.floor(i%10/2), i%2], (x&15) | ((x>>4)<<8))
    }
  } else if (op === 'captured') {
    check('alignment_bits', args.map(Number), Number(expected))
  } else if (op === 'natural') {
    const data = Buffer.from(args.pop(), 'hex')
    new Uint8Array(w.memory.buffer).set(data, p+16)
    view.setUint32(p+4, p+16, true)
    view.setUint32(p+8, data.length, true)
    check('natural_bytes', [...args.map(Number), p+4], Number(expected))
  } else if (op.endsWith('_bits')) {
    const values = args.map((x, i) => (op === 'point_bits' && i >= 6 || op === 'offset_bits' && i === 6) ? BigInt(x) : Number(x))
    view.setBigUint64(p, 42n, true)
    if (w['laser_gd_' + op](...values, p) || view.getBigUint64(p, true) !== BigInt(expected)) throw Error(row)
    count++
  } else check(op, args.map(Number), Number(expected))
}
console.log(count)
