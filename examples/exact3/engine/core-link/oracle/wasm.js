const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const vm = require("node:vm")
const bounded = process.argv[4] === "bounded"
const addr = api.memory.grow(1) * 65536
const bytes = new Uint8Array(api.memory.buffer)
let count = 0
for (const [name, test] of Object.entries(api)) {
  if (!/^(laser_)?test_cl_/.test(name)) continue
  bytes[addr] = 0
  const status = bounded ? vm.runInNewContext("test(addr)", {test,addr}, {timeout: 3000}) : test(addr)
  if (status !== 0 || bytes[addr] !== 1) throw Error(name)
  count++
}
if (count !== Number(process.argv[3]) || !count) throw Error("missing exports " + count)
console.log(count + "/" + count + " passed")
