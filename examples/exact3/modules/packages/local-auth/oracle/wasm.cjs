const moduleBytes = require("fs").readFileSync(process.argv[2] || "replay.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
let passed = 0
for (const [name, test] of Object.entries(api)) {
  if (!name.startsWith("laser_test_")) continue
  const output = new Uint8Array(api.memory.buffer)
  output[64] = 0
  if (test(64) !== 0 || output[64] !== 1) throw Error(name)
  passed++
}
console.log(passed)
