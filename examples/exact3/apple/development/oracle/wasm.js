const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2] || "replay.wasm"))
const e = new WebAssembly.Instance(mod, {}).exports
const at = e.memory.grow(1)*65536
const result = new Uint8Array(e.memory.buffer,at,1)
let count=0
for (const [name,fn] of Object.entries(e)) {
  if (!name.startsWith("laser_test_")) continue
  result[0]=0
  const status=fn(at)
  if (status!==0 || result[0]!==1) throw Error("mismatch "+name+" "+status)
  ++count
}
console.log(count)
