// Use the Rust-checked lexer row for a real state expression, then vary
// the caller's occurrence count and the disjoint output loans.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(wasm).exports
const heap = api.memory.grow(1) * 65536
const mem = Buffer.from(api.memory.buffer, heap)
const calls = require('node:zlib').inflateSync(fs.readFileSync('oracle/calls.bin.zlib'))
let i = 0, inputs, midi
while (i < calls.length) {
    const op = calls.readUInt32LE(i)
    i += 24
    const parts = Array.from({length: 13}, () => {
        const n = calls.readUInt32LE(i)
        i += 4 + n
        return calls.subarray(i - n, i)
    })
    if (op === 0 && parts[2].toString() === 'expect state x == false') {
        inputs = parts.slice(0, 4)
    }
    if (op === 0 && parts[2].toString() === 'tap midi "x" 90 3c 00 08 4C 0e ff') {
        midi = parts.slice(0, 4)
    }
}
assert(inputs && midi)
const max = 0xffffffff
function run({op=0, pos=0, count=max-1, sizes={}, invalid=-1, data=inputs}={}) {
    mem.fill(0)
    const widths = [4,1,1,1,4,4,8,4,1,4,1,4,1,4,4]
    const args = widths.map((unit, index) => {
        const offset = 256 + index * 1024
        const part = data[index]
        if (part) part.copy(mem, offset)
        const length = sizes[index] ?? (part ? part.length/unit : 128)
        mem.writeUInt32LE(heap + offset, index*8)
        mem.writeUInt32LE(length, index*8+4)
        if (invalid===index) mem[offset]=255
        return heap+index*8
    })
    assert.equal(api.laser_cs_steps_parse(op,pos,count,...args,heap+128),0)
    const result = mem.readUInt32LE(128)
    if (!result && data===inputs) assert.equal(mem.readUInt32LE(256+11*1024+4), count+1)
    return result
}
assert.equal(run(), 0)
assert.equal(run({count:max}), 7)
assert.equal(run({pos:6,op:5,count:max}), 501)
assert.equal(run({op:6}), 7)
assert.equal(run({sizes:{4:7,0:0},invalid:1}), 3)
assert.equal(run({pos:7,invalid:1}), 4)
assert.equal(run({sizes:{0:76},invalid:1}), 4)
assert.equal(run({invalid:1,op:6}), 1)
assert.equal(run({invalid:2,op:6}), 1)
assert.equal(run({invalid:3,op:6,sizes:{3:1}}), 1)
for (const [k,v] of Object.entries({4:8,5:16,6:16,7:2,8:1,10:1,11:4})) {
    assert.equal(run({sizes:{[k]:v}}),0)
    assert.equal(run({sizes:{[k]:v-1}}),3)
}
for (const index of [9,13]) {
    assert.equal(run({data:midi,count:0,sizes:{[index]:7}}),0)
    assert.equal(run({data:midi,count:0,sizes:{[index]:6}}),3)
}
console.log('expression, capacity and precedence checks passed')
