const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = api.memory.buffer.byteLength
api.memory.grow(1)
let n = 0
for (const name of Object.keys(api)) {
  if (!name.includes('test_cp_')) continue
  const result = api[name](ptr)
  const value = new DataView(api.memory.buffer).getUint32(ptr, true)
  if (result || value) throw Error(name+' returned '+result+' '+value)
  n++
}
if (!n) throw Error('no wasm exports')
console.log(n+' tests passed')
