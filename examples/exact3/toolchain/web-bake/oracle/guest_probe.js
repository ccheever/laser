// The zero-result stubs exist only in a separate copy of the guest.
// Establish the reference behavior before trying any skipped call.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const [stock, linked] = process.argv.slice(2).map(p => new WebAssembly.Module(fs.readFileSync(p)))
function run(mod, skip) {
    const e = new WebAssembly.Instance(mod).exports
    if (skip !== undefined) e.test_skip(skip)
    const obj = e.open()
    assert.ok(obj)
    const empty = e.alloc(0)
    assert.ok(empty)
    e.free(empty, 0)
    const call = Buffer.concat([
        Buffer.from([7,2,0,0,0,2,17,0,0,0]), Buffer.from('countOtherLetters'),
        Buffer.from([6,1,0,0,0,2,3,0,0,0,98,98,98])
    ])
    const p = e.alloc(call.length)
    new Uint8Array(e.memory.buffer, p, call.length).set(call)
    const r = e.answer(obj, p, call.length)
    const q = Number(r & 0xffffffffn), n = Number(r >> 32n)
    const reply = Buffer.from(new Uint8Array(e.memory.buffer, q, n))
    e.free(p, call.length)
    e.free(q, n)
    // Freed transfers may be reused. Keeping them all exceeds 64 MiB.
    for (let i = 0; i < 70; ++i) e.free(e.alloc(1 << 20), 1 << 20)
    return reply
}
const reference = run(stock)
assert.equal(reference.readDoubleLE(1), 3)
assert.deepEqual(run(linked, 0), reference)
const names = ['open', 'alloc', 'free', 'give', 'answer', 'wire']
for (const [i,name] of names.entries()) {
    let got
    try { got = run(linked, i+1) } catch (e) {
        if (!(e instanceof WebAssembly.RuntimeError || e instanceof assert.AssertionError)) throw e
        continue
    }
    assert.notDeepEqual(got, reference, name)
}
// Errors across this Wasm ABI are traps. Use fresh instances so no
// subsequent case depends on unwinding or on memory after a panic.
const head = [7,2,0,0,0,2,0,0,0,0]
const empty = [6,0,0,0,0]
const bad = [
    [], [3], [7,0,0,0,0], [...head,3], [...head,...empty,0],
    [...head,6,1,0,0,0,8], [...head,6,1,0,0,0,...Array(63).fill(5),3],
    [...head,6,1,0,0,0,2,1,0,0,0,255], [...head,...empty],
]
for (const input of bad) {
    for (const mod of [stock, linked]) {
        const e = new WebAssembly.Instance(mod).exports
        const obj = e.open(), p = e.alloc(input.length)
        new Uint8Array(e.memory.buffer, p, input.length).set(input)
        assert.throws(() => e.answer(obj,p,input.length), WebAssembly.RuntimeError)
    }
}
console.log(JSON.stringify({names, traps: bad.length}))
