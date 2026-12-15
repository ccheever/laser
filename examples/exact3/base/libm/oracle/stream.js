// Stream [x, y, z, expected] words. Keep memory bounded for long runs.
const fs = require("node:fs")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const size = 1 << 20
const ptr = w.memory.grow(17) * 65536
const view = new DataView(w.memory.buffer)
const data = Buffer.from(w.memory.buffer, ptr + 16, size)
const check = w["laser_batch_" + process.argv[3]]
let total = 0
for (;;) {
  let n = 0
  while (n < size) {
    const r = fs.readSync(0, data, n, size-n)
    if (!r) break
    n += r
  }
  if (n % 32) throw Error("truncated word")
  if (!n) break
  view.setUint32(ptr, ptr + 16, true)
  view.setUint32(ptr+4, n/8, true)
  if (check(ptr,ptr+8)) throw Error("K trap")
  const index = view.getUint32(ptr+8,true)
  if (index) throw Error("mismatch at "+(total+index-1))
  total += n/32
}
if (total !== Number(process.argv[4])) throw Error("wrong count "+total)
console.log("wasm",process.argv[3],total)
