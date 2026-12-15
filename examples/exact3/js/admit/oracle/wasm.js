// The wasm32 C ABI passes each slice descriptor indirectly.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const cases = fs.readFileSync('cases')
const matched = fs.readFileSync('matched')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2] || 'admit.wasm'))
const e = new WebAssembly.Instance(mod).exports
const base = e.__heap_base.value
e.memory.grow(192)
const mem = Buffer.from(e.memory.buffer)
function descriptor(offset, ptr, len) {
  mem.writeUInt32LE(ptr, base + offset)
  mem.writeUInt32LE(len, base + offset + 4)
  return base + offset
}
function main() {
  let at = 0
  let calls = 0
  for (let start = 0; start <= cases.length;) {
    let end = cases.indexOf(255, start)
    if (end < 0) end = cases.length
    const n = end - start
    const src = base + 48
    const t = (src + n + 3) & ~3
    const words = n * 18 + 36
    const buf = t + words * 4
    const dst = buf + n
    cases.copy(mem, src, start, end)
    for (let origin = 0; origin < 2; origin++) {
      for (let grants = 0; grants < 8; grants++) {
        for (const run of [e.laser_ja_admit_source, e.laser_ja_admit_and_rewrite_traps]) {
          const expected = matched.readUInt32LE(at)
          at += 4
          const status = run(descriptor(0, src, n), origin, grants, descriptor(8, t, words),
            descriptor(16, buf, n), descriptor(24, dst, expected), base + 32)
          if (status || mem.readUInt32LE(base + 32)!==expected ||
              !mem.subarray(dst, dst + expected).equals(matched.subarray(at, at + expected))) {
            console.log('mismatch differential', calls, 'status',status)
            process.exitCode = 7
            return
          }
          at += expected
          calls++
        }
      }
    }
    start = end + 1
  }
  assert.equal(at, matched.length)
  console.log(calls, 'wasm32 calls matched verified native bytes')
}
main()
