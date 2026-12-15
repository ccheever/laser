const fs = require('node:fs')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(4) * 65536
const view = new DataView(w.memory.buffer)
let count = 0
for (const row of fs.readFileSync('simple/oracle/vectors.tsv','utf8').trim().split('\n')) {
  const data = Buffer.from(row.split('\t')[1], 'hex')
  new Uint8Array(w.memory.buffer).set(data, p+16)
  view.setUint32(p, p+16, true)
  view.setUint32(p+4, data.length, true)
  view.setUint32(p+8, 0, true)
  if (w.laser_gd_simple_replay(p,p+8) || view.getUint32(p+8,true)!==1) throw Error(row)
  count++
}
for (const row of fs.readFileSync('simple/oracle/traces.tsv','utf8').trim().split('\n')) {
  const data = Buffer.from(row, 'hex')
  new Uint8Array(w.memory.buffer).set(data, p+16)
  view.setUint32(p, p+16, true)
  view.setUint32(p+4, data.length, true)
  view.setUint32(p+8, 0, true)
  if (w.laser_gd_simple_trace(p,p+8) || view.getUint32(p+8,true)!==1) throw Error(row)
  count++
}
let guards = 0
for (const name of Object.keys(w).filter(name => name.startsWith('laser_test_gd_simple_'))) {
  view.setUint8(p, 0)
  if (w[name](p) || view.getUint8(p) !== 1) throw Error(name)
  guards++
}
console.log(count, guards)
