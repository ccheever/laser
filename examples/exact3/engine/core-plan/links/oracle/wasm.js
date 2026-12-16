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
if (process.argv[3] === '--holders') process.exit(0)
const spaces = new Set(fs.readFileSync(process.argv[3], 'utf8').trim().split(/\s+/).map(Number))
let scalars = 0
for (let i = 0; i <= 0x10ffff; i++) {
  if (i >= 0xd800 && i <= 0xdfff) continue
  const status = wasm.laser_base_whitespace(i, result)
  if (status !== 0 || new Uint8Array(wasm.memory.buffer)[result] !== Number(spaces.has(i)))
    throw Error("whitespace mismatch at scalar " + i)
  scalars++
}
console.log(scalars)
