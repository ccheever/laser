const [path, ...names] = process.argv.slice(2)
const bytes = require("node:fs").readFileSync(path)
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const out = api.memory.grow(1) * 65536
for (const name of names) {
  new Uint8Array(api.memory.buffer)[out] = 0
  if (api[name](out) || new Uint8Array(api.memory.buffer)[out] !== 1) throw Error(name)
}
console.log(names.length)
