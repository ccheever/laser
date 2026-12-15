import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
let calls = 0
for (const row of readFileSync("oracle/vectors.tsv","utf8").trimEnd().split("\n")) {
    const [op, m, a, b, status, answer] = row.split("\t")
    if (op !== "turn") continue
    const expected = Buffer.from(answer,"hex")
    for (const short of expected.length ? [0,1] : [0]) {
        // Reserve host pages beyond the current K heap before each call.
        const h = k.memory.grow(1)*65536
        let ram = Buffer.from(k.memory.buffer)
        let at = h+64
        function slice(offset, bytes, size=1) {
            ram.writeUInt32LE(at,h+offset)
            ram.writeUInt32LE(bytes.length/size,h+offset+4)
            bytes.copy(ram,at)
            at += bytes.length
            return h+offset
        }
        const code = slice(16,Buffer.alloc(4,255),4)
        const left = slice(0,Buffer.from(a,"hex"))
        const right = slice(8,Buffer.from(b,"hex"))
        const start = at
        const dst = slice(24,Buffer.alloc(expected.length-short))
        assert.equal(k.laser_web_draw_turn(left,right,+m,code,dst,h+32),0)
        ram=Buffer.from(k.memory.buffer)
        assert.equal(Number(ram.readBigInt64LE(h+32)),short ? -1 : expected.length)
        if (!short) {
            assert.equal(ram.readUInt32LE(h+64),+status)
            assert.deepEqual(ram.subarray(start,at),expected)
        }
        calls++
    }
}
assert(calls>0)
console.log(JSON.stringify({calls,bytes:binary.length}))
