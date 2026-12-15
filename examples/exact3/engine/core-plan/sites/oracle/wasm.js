const fs = require('node:fs')
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = wasm.memory.buffer.byteLength
wasm.memory.grow(1)
let n = 0
for (const name of Object.keys(wasm)) {
  if (!name.includes('test_cp_')) continue
  const result = wasm[name](ptr)
  const value = new DataView(wasm.memory.buffer).getUint32(ptr, true)
  if (result !== 0 || value !== (name.endsWith('_clock') ? 1 : 0)) throw Error(name+' returned '+result+' '+value)
  n++
}
if (!n) throw Error('no wasm exports')
console.log(n+' tests passed')
