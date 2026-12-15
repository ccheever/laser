const fs = require('node:fs')
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const names = Object.keys(wasm).filter(x => x.startsWith('laser_test_cp_clocks_'))
if (!names.length) throw Error('missing test exports')
const ptr = wasm.memory.grow(1) * 65536
const output = new Uint8Array(wasm.memory.buffer)
for (const name of names) {
  output[ptr] = 0
  if (wasm[name](ptr) !== 0 || output[ptr] !== 1) throw Error(name)
}
console.log(names.length + '/' + names.length + ' passed')
