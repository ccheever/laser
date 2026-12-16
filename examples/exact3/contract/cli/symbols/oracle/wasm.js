const fs = require('node:fs')
const assert = require('node:assert/strict')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('symbols.wasm'))).exports
const cases = JSON.parse(fs.readFileSync('cases.json'))
const start = w.memory.grow(1) * 65536
for (const [name, input, text] of cases) {
    const answer = Buffer.from(text)
    const output = start + 24 + input.length
    const size = output + answer.length
    if (size > w.memory.buffer.byteLength)
        w.memory.grow(Math.ceil((size-w.memory.buffer.byteLength)/65536))
    const view = new DataView(w.memory.buffer)
    for (const [i, x] of [start+24, input.length, output, answer.length].entries())
        view.setUint32(start+4*i,x,true)
    new Uint8Array(w.memory.buffer,start+24,input.length).set(input)
    assert.equal(w['laser_cli_symbol_'+name](start,start+8,start+16),0)
    assert.equal(Number(view.getBigInt64(start+16,true)),answer.length)
    assert.deepEqual(Buffer.from(w.memory.buffer,output,answer.length),answer)
}
console.log(cases.length)
