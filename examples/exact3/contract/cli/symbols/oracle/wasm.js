const fs = require('node:fs')
const assert = require('node:assert/strict')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('symbols.wasm'))).exports
const cases = JSON.parse(fs.readFileSync('cases.json'))
const start = w.memory.grow(1) * 65536
function invoke(name, input, capacity) {
    const output = start + 24 + input.length
    const size = output + capacity + 1
    if (size > w.memory.buffer.byteLength)
        w.memory.grow(Math.ceil((size-w.memory.buffer.byteLength)/65536))
    let view = new DataView(w.memory.buffer)
    for (const [i, x] of [start+24, input.length, output, capacity].entries())
        view.setUint32(start+4*i,x,true)
    new Uint8Array(w.memory.buffer,start+24,input.length).set(input)
    view.setUint8(output+capacity,0xcc)
    assert.equal(w['laser_cli_'+name](start,start+8,start+16),0,name)
    view = new DataView(w.memory.buffer)
    assert.equal(view.getUint8(output+capacity),0xcc)
    const n = Number(view.getBigInt64(start+16,true))
    assert.ok(n<=capacity)
    if (n<0) return n
    return Buffer.from(w.memory.buffer,output,n)
}
for (const [name, input, text] of cases) {
    const answer = Buffer.from(text)
    assert.deepEqual(invoke(name,input,answer.length),answer,name)
    if (answer.length) assert.equal(invoke(name,input,answer.length-1),-1,name)
}
for(const name of new Set(cases.map(c=>c[0])))
    assert.equal(invoke(name,[],32),-2,name)
console.log(cases.length)
