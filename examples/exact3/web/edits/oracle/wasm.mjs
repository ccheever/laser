import { readFileSync } from "node:fs"
import assert from "node:assert/strict"

const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const heap = Number(k.__heap_base?.value ?? k.memory.buffer.byteLength)
const rows = readFileSync(process.argv[3], "utf8").trimEnd().split("\n").map(s => JSON.parse(s))
for (const [before, after, token, expected] of rows) {
    const a = Buffer.from(before), b = Buffer.from(after)
    const size = 64 + a.length + b.length
    const required = heap + size * 128
    if (k.memory.buffer.byteLength < required)
        k.memory.grow(Math.ceil((required - k.memory.buffer.byteLength) / 65536))
    const mem = Buffer.from(k.memory.buffer)
    let at = heap, ptr = heap + 128
    function slice(len, stride, src) {
        const descriptor = at
        mem.writeUInt32LE(ptr, at)
        mem.writeUInt32LE(len, at + 4)
        if (src) src.copy(mem, ptr)
        at += 8
        ptr += (len * stride + 7) & ~7
        return descriptor
    }
    const x = slice(a.length, 1, a), y = slice(b.length, 1, b)
    const dst = ptr, result = heap + 80
    assert.equal(k.laser_web_paint_shift(x, y, Number(token), slice(5, 8),
        slice(size * 5, 4), slice(size * 11, 4), slice(14, 4), slice(size, 4),
        slice(size * 4, 1), result), 0)
    const tag = mem.readInt32LE(result)
    assert.equal(tag, !expected ? 0 : expected.file === "app.contract" ? 1 : 2)
    if (tag) {
        for (const [i, key] of ["start", "end", "line", "column", "delta"].entries())
            assert.equal(mem.readBigInt64LE(dst + 8 * i), BigInt(expected[key]))
    }
}
console.log(rows.length)
