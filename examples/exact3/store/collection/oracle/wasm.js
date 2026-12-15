const bytes = require('node:fs').readFileSync(process.env.S + '/' + (process.argv[2] || 'replay.wasm'))
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = w.__heap_base.value
w.memory.grow(1)
let n = 0
for (const [name, fn] of Object.entries(w)) {
  if (!name.startsWith('laser_test_col_')) continue
  const value = new Uint8Array(w.memory.buffer, ptr, 1)
  value[0] = 0
  if (fn(ptr) !== 0 || value[0] !== 1) throw Error(name)
  n++
}
if (!n) throw Error('no tests')
console.log(n)
