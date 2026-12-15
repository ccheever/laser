const fs = require('node:fs')
const [path, name] = process.argv.slice(2)
const instance = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path)))
const wasm = instance.exports
const addr = 1024
const fn = wasm['laser_' + name] || wasm[name]
if (fn(addr) !== 0 || new Uint8Array(wasm.memory.buffer)[addr] !== 1) {
  throw Error('wasm replay disagreement')
}
