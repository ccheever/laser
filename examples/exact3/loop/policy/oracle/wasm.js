const mod = new WebAssembly.Module(require('fs').readFileSync('tests.wasm'))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const mem = new Uint8Array(api.memory.buffer)
let count = 0
for (const name of Object.keys(api)) {
  if (!name.startsWith('laser_test_lo_policy_')) continue
  mem[ptr] = 0
  let rc
  try {
    rc = api[name](ptr)
  } catch (error) {
    console.error(name, error)
    process.exit(1)
  }
  if (rc || mem[ptr] !== 1) {
    console.error(name,rc,mem[ptr])
    process.exit(1)
  }
  count++
}
if (!count) throw Error('missing tests')
console.log(count)
