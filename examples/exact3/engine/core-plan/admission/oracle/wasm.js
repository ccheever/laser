const api = new WebAssembly.Instance(new WebAssembly.Module(require('node:fs').readFileSync('suite.wasm'))).exports
const ptr = api.memory.buffer.byteLength
api.memory.grow(1)
const view = new DataView(api.memory.buffer)
let passed = 0
for (const name of Object.keys(api).filter(k => k.includes('test_cp_admission_'))) {
  view.setUint32(ptr, 1, true)
  if (api[name](ptr) || view.getUint32(ptr, true)) throw Error(name)
  passed++
}
console.log(passed)
