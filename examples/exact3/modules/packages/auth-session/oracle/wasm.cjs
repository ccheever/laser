const moduleBytes = require("fs").readFileSync(process.argv[2] || "replay.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports

// A mutant that stops advancing past '&' must fail the same replay as
// a wrong return value. Bound execution separately from build and I/O.
function replay() {
  let passed = 0
  for (const [name, test] of Object.entries(api)) {
    if (!name.startsWith("laser_test_")) continue
    const output = new Uint8Array(api.memory.buffer)
    output[64] = 0
    if (test(64) !== 0 || output[64] !== 1) throw Error(name)
    passed++
  }
  console.log(passed)
}
require("node:vm").runInNewContext("replay()", { replay }, { timeout: 10000 })
