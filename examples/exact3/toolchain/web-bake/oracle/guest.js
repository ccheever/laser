// Replay the real exported calls against the reference and linked guests.
// Addresses are private to an instance. Compare the data they designate.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const guests = process.argv.slice(1).map(path => {
    const mod = new WebAssembly.Module(fs.readFileSync(path))
    assert.deepEqual(WebAssembly.Module.imports(mod), [])
    const e = new WebAssembly.Instance(mod).exports
    const obj = e.open()
    assert.ok(obj)
    return bytes => {
        const ptr = e.alloc(bytes.length)
        const view = new Uint8Array(e.memory.buffer, ptr, bytes.length)
        assert.ok(view.every(x => x === 0))
        view.set(bytes)
        const span = e.answer(obj, ptr, bytes.length)
        const out = Number(span & 0xffffffffn)
        const size = Number(span >> 32n)
        const reply = Buffer.from(new Uint8Array(e.memory.buffer, out, size))
        e.free(ptr, bytes.length)
        e.free(out, size)
        return {reply, span, obj}
    }
})
assert.equal(guests.length, 2)
function header(tag, len) {
    const b = Buffer.alloc(5)
    b[0] = tag
    b.writeUInt32LE(len, 1)
    return b
}
function string(text) {
    return Buffer.concat([header(2, Buffer.byteLength(text)), Buffer.from(text)])
}
let serial = 0
for (const text of ['', 'bb', 'b\0bbb', '🌍十b', 'b'.repeat(65536)]) {
    const input = Buffer.concat([header(7, 2), string('countOtherLetters'), header(6, 1), string(text)])
    const [{reply:reference, span, obj}, {reply:linked}] = guests.map(run => run(input))
    assert.deepEqual(reference, linked)
    assert.equal(reference[0], 0)
    assert.equal(reference.readDoubleLE(1), text.split('b').length - 1)
    // Keep heap addresses out of the cross-host receipt.
    if (text.length < 100) {
        const bytes = Array.from(input, n => '\\x' + n.toString(16).padStart(2, '0')).join('')
        console.log('pub fn test_wb_guest_trace_' + serial++ + '() -> bool:')
        console.log('\treturn wb_guest_trace(input: b"' + bytes + '", obj: ' + obj +
            ', source: ' + input.readUInt32LE(6) + ', size: ' + reference.length +
            ', high: ' + (span & 0xffffffff00000000n) + ')')
    }
}
