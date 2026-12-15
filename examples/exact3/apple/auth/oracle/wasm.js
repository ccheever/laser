// Each replay has a scalar result and no arguments.
const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const {exports: api} = new WebAssembly.Instance(mod, {})
const tests = Object.keys(api).filter(k => k.includes("test_aa_"))
const ptr = api.memory.grow(1) * 65536
for (const name of tests) {
  if (api[name](ptr) || new Uint8Array(api.memory.buffer)[ptr] !== 1) throw Error(name)
}
console.log(tests.length)
