import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const heap = Number(k.__heap_base.value)
const rows = readFileSync(process.argv[3])
k.memory.grow(Math.ceil((rows.length+64)/65536))
const ram = Buffer.from(k.memory.buffer)
ram.writeUInt32LE(heap+16, heap)
ram.writeUInt32LE(rows.length, heap+4)
rows.copy(ram, heap+16)
ram.writeUInt32LE(0xffffffff, heap+8)
assert.equal(k.laser_web_sanitize_rows(heap, heap+8), 0)
assert.equal(ram.readUInt32LE(heap+8), 0, "first mismatched row")
assert.deepEqual(ram.subarray(heap+16,heap+16+rows.length), rows)
const tests = Object.keys(k).filter(key => key.startsWith("laser_test_web_"))
assert(tests.length>0)
for (const name of tests) {
    ram.writeUInt32LE(0, heap)
    assert.equal(k[name](heap), 0, name)
    assert.equal(ram[heap], 1, name)
}
console.log(JSON.stringify({bytes: binary.length, private_cases: tests.length}))
