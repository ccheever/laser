import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const heap = Number(k.__heap_base.value)
let calls = 0

// clang passes the two u32 fields of a by-value slice indirectly on wasm32.
function call(name, args, capacity, expected) {
    const required = heap + 128 + args.reduce((n, arg) => n + (arg.length ?? 0), 0) + capacity
    if (k.memory.buffer.byteLength < required) {
        k.memory.grow(Math.ceil((required - k.memory.buffer.byteLength) / 65536))
    }
    const ram = Buffer.from(k.memory.buffer)
    let ptr = heap + 64
    let at = heap
    function slice(len) {
        const d = at
        ram.writeUInt32LE(ptr, d)
        ram.writeUInt32LE(len, d + 4)
        ptr += len
        at += 8
        return d
    }
    const inputs = args.map(a => {
        if (typeof a === "number") return a
        a.copy(ram, ptr)
        return slice(a.length)
    })
    const start = ptr
    const dst = slice(capacity)
    const result = heap + 48
    ram.fill(0xa5, start, ptr + 1)
    ram.writeBigInt64LE(-99n, result)
    assert.equal(k["laser_web_" + name](...inputs, dst, result), 0, name)
    const n = Number(ram.readBigInt64LE(result))
    assert.equal(n, typeof expected === "number" ? expected : expected.length)
    if (n >= 0) assert.deepEqual(ram.subarray(start, start + n), expected)
    assert.equal(ram[ptr], 0xa5)
    calls++
}

for (const row of readFileSync("oracle/vectors.tsv", "utf8").trimEnd().split("\n")) {
    const [op, arg, raw, expectedHex] = row.split("\t")
    const bytes = Buffer.from(raw, "hex")
    const expected = Buffer.from(expectedHex, "hex")
    if (op === "defaults") {
        const ram = Buffer.from(k.memory.buffer)
        assert.equal(k.laser_web_history_default(heap), 0)
        assert.equal(ram.readUInt32LE(heap), expected[0])
        assert.equal(k.laser_web_embed_defaults(heap), 0)
        assert.equal(ram.readUInt32LE(heap), expected[1])
        assert.equal(ram.readUInt32LE(heap + 4), expected[2])
        calls += 2
        continue
    }
    const name = op === "shadow" ? "shadow_css" : op === "light" ? "light_scope_css" : "embed_adapter"
    const args = op === "shadow" ? [bytes] : [op === "light" ? Buffer.from(arg, "hex") : Number(arg), bytes]
    call(name, args, expected.length, expected)
    if (expected.length) call(name, args, expected.length - 1, -1)
}
call("shadow_css", [Buffer.of(0xff)], 0, -2)
const tests = Object.keys(k).filter(key => key.startsWith("laser_test_web_"))
assert.equal(tests.length, Number(process.argv[3] ?? 0))
for (const name of tests) {
    const ram = Buffer.from(k.memory.buffer)
    ram.writeUInt32LE(0, heap)
    assert.equal(k[name](heap), 0, name)
    assert.equal(ram[heap], 1, name)
    calls++
}
console.log(JSON.stringify({calls, bytes: binary.length}))
