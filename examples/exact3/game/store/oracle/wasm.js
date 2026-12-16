const bytes = require("node:fs").readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_gs_"))
if (!tests.length) throw Error("No exported store tests")
const ptr = api.memory.grow(1) * 65536
// An arena may grow memory and detach a previous view during a call.
for (const test of tests) {
  new Uint8Array(api.memory.buffer)[ptr] = 0
  const status = api[test](ptr)
  if (status || new Uint8Array(api.memory.buffer)[ptr] !== 1) throw Error(test + " status " + status)
}
console.log(tests.length)
