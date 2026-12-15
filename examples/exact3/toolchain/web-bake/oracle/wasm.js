const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleBytes = new WebAssembly.Module(fs.readFileSync('wb.wasm'))
assert.deepEqual(WebAssembly.Module.imports(moduleBytes), [])
const e = new WebAssembly.Instance(moduleBytes).exports
const ptr = e.__heap_base.value
e.memory.grow(1)
const bytes = new DataView(e.memory.buffer)
const expected = fs.readFileSync(process.argv[2], 'utf8')
let cases = 0
for (const [, which, value] of expected.matchAll(/wb_limit\((\d+)\)==(\d+)/g)) {
    assert.equal(e.laser_wb_limit(Number(which), ptr), 0)
    assert.equal(bytes.getBigUint64(ptr, true), BigInt(value))
    cases++
}
assert.equal(cases, 2)
console.log(cases)
