const fs = require('node:fs')
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const names = Object.keys(wasm).filter(s => /^(laser_)?test_cp_/.test(s))
if (names.length !== Number(process.argv[3])) throw Error(names.length)
for (const name of names) {
  const offset = wasm.memory.buffer.byteLength - 1
  const bytes = new Uint8Array(wasm.memory.buffer)
  bytes[offset] = 0
  if (wasm[name](offset) !== 0 || bytes[offset] !== 1) throw Error(name)
}
console.log(names.length, 'passed')
