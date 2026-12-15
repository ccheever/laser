const fs = require('node:fs')
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = wasm.memory.grow(1)*65536
let count = 0
for (const [name,fn] of Object.entries(wasm)) {
  if (!/^(laser_)?test_cp_display_/.test(name)) continue
  new Uint8Array(wasm.memory.buffer)[ptr] = 0
  if (fn(ptr) !== 0 || new Uint8Array(wasm.memory.buffer)[ptr] !== 1) throw Error(name)
  count++
}
if (!count) throw Error('missing wasm tests')
console.log(count+'/'+count+' passed')
