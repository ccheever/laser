const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const tests = Object.keys(wasm).filter(name => name.startsWith("laser_test_"))
if (!tests.length) throw Error("missing Wasm tests")
const p = wasm.memory.grow(1) * 65536
for (const name of tests) {
  const result = new DataView(wasm.memory.buffer)
  const batch = /^laser_test_bt_[0-9]+$/.test(name)
  result.setUint32(p, batch ? 999 : 0, true)
  const status = wasm[name](p)
  const code = batch ? result.getUint32(p, true) : result.getUint8(p)
  if (status || code !== (batch ? 0 : 1)) throw Error(JSON.stringify({name, status, code}))
}
console.log(tests.length)
