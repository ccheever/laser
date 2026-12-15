const fs = require('node:fs')
const moduleBytes = fs.readFileSync(process.argv[2])
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const tests = Object.keys(e).filter(k => k.startsWith("laser_test_ec_"))
if (!tests.length) throw Error("no tests exported")
const p = Number(e.__heap_base.value)
e.memory.grow(1)
const data = new Uint8Array(e.memory.buffer)
// The zero-length input must be refused at entry, before a heap read.
if (e.laser_ec_median) {
  data.fill(0, p, p + 24)
  if (e.laser_ec_median(p, p+16) !== 4) throw Error("empty median precondition")
}
if (e.laser_ec_waiting) {
  // A two-word cursor may never authorize a missing pool loan.
  data.fill(0,p,p+48)
  const view = new DataView(e.memory.buffer)
  view.setUint32(p+8,p+32,true)
  view.setUint32(p+12,2,true)
  if (e.laser_ec_waiting(p,1n,0n,1,p+8,p+16) !== 4) throw Error("short pool precondition")
}
if (e.laser_ec_ratio) {
  const view = new DataView(e.memory.buffer)
  view.setUint32(p,p+32,true)
  view.setUint32(p+4,6,true)
  if (e.laser_ec_ratio(p,5,p+16) !== 4) throw Error("bad ratio index")
}
for (const name of tests) {
  data[p] = 0
  if (e[name](p) !== 0 || data[p] !== 1) throw Error(name)
}
console.log(tests.length, "wasm replays")
