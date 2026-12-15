const fs = require("node:fs")
const { exports: wasm } = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const result = wasm.memory.grow(1) * 65536
const names = Object.keys(wasm).filter(name => name.startsWith("laser_test_cp_links_"))
if (!names.length) throw Error("missing replay exports")
for (const name of names) {
  const status = wasm[name](result)
  if (status !== 0 || new Uint8Array(wasm.memory.buffer)[result] !== 1)
    throw Error(name + " failed, status " + status)
}
console.log(names.length)
