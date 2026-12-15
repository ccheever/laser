// One list element, a length-prefixed string. Lend the actual bytes so
// neither side of the count guard can be masked by a truncated input.
const fs = require("node:fs")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const max = 1 << 26
const slice = w.memory.grow(1 + max / 65536) * 65536
const data = slice + 16
const mem = new Uint8Array(w.memory.buffer)
const dv = new DataView(w.memory.buffer)
dv.setUint32(slice, data, true)
mem.set([6, 1, 0, 0, 0, 2], data)
function check(n, expected) {
  dv.setUint32(slice + 4, n + 10, true)
  dv.setUint32(data + 6, n, true)
  dv.setBigUint64(slice + 8, 99n, true)
  if (w.laser_ibx_list(slice, slice + 8) !== 0) throw Error("ibx_list trapped")
  if (dv.getBigUint64(slice + 8, true) !== expected) throw Error("laser_test_ibx_list_count_limit")
}
check(max - 1, 0n)
check(max, 0n)
check(max + 1, (BigInt(max + 1) << 32n) | 5n)
console.log("List count limit and first refusal passed")
