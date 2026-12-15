import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const heap = k.memory.buffer.byteLength
let calls = 0

// clang passes the two u32 fields of a by-value slice indirectly on wasm32.
function call(name, args, capacity, expected) {
    const required = heap + 128 + args.reduce((n, arg) => n + (arg.length ?? 0), 0) + capacity
    if (k.memory.buffer.byteLength < required) {
        k.memory.grow(Math.ceil((required - k.memory.buffer.byteLength) / 65536))
    }
    let ram = Buffer.from(k.memory.buffer)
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
    ram = Buffer.from(k.memory.buffer)
    const n = Number(ram.readBigInt64LE(result))
    assert.equal(n, typeof expected === "number" ? expected : expected.length)
    if (n >= 0) assert.deepEqual(ram.subarray(start, start + n), expected)
    assert.equal(ram[ptr], 0xa5)
    calls++
}

for (const line of readFileSync("oracle/vectors.tsv", "utf8").split("\n").filter(Boolean)) {
    const [op, f, input, key, result] = line.split("\t")
    const s=Buffer.from(input,"hex"), arg=Buffer.from(key,"hex"), expected=Buffer.from(result,"hex")
    const args = {select:[s,arg,+f], attach:[+f], sender:[s,+f], boot:[s,+f],
        wire:[s,+f,Buffer.alloc(4)]}[op]
    if(!args) continue
    const size=op==="select"?expected.length:Math.max(s.length,expected.length)+4096
    call(op==="wire"?"route_requests_emit":"routing_"+op,args,size,expected.toString()==="REFUSE"?-3:expected)
}
console.log(calls)
