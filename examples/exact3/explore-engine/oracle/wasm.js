const bytes = require('node:fs').readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(k => k.startsWith('laser_test_ee_'))
const ptr = api.memory.grow(1) * 65536
const result = new Uint8Array(api.memory.buffer)
for (const k of tests) {
  result[ptr] = 0
  if (api[k](ptr) !== 0 || result[ptr] !== 1) throw Error(k)
}
console.log(tests.length)
