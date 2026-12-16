const fs = require("node:fs")
const moduleBytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_lc_"))
if (!tests.length) throw Error("missing test exports")
const result = api.memory.grow(1) * 65536
for (const name of tests) {
  const dst = new DataView(api.memory.buffer)
  dst.setUint8(result, 0)
  const status = api[name](result)
  // Growing Wasm memory during a case detaches the pre-call buffer.
  const reply = new DataView(api.memory.buffer)
  if (status || reply.getUint8(result) !== 1) throw Error(name + " failed with " + status)
}
console.log(tests.length)
