// Count entries to local K functions in a copy of the unoptimized,
// freestanding replay. The regular checks run the original module.
const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const original = new WebAssembly.Module(bytes)
if (WebAssembly.Module.imports(original).length) throw new Error("expected no imports")
const base = new WebAssembly.Instance(original).exports.memory.buffer.byteLength
const names = []
let i = 8 // magic + version

function read() {
    let x = 0
    for (let shift = 0; shift <= 28; shift += 7) {
        const b = bytes[i++]
        x += (b & 127) * 2 ** shift
        if (b < 128) return x
    }
    throw new Error("invalid unsigned LEB128")
}

function leb(value, signed = false) {
    const out = []
    while (value >= (signed ? 64 : 128)) {
        out.push((value & 127) | 128)
        value >>>= 7
    }
    out.push(value)
    return Buffer.from(out)
}

function exportsByIndex() {
    const n = read()
    for (let j = 0; j < n; j++) {
        const len = read()
        const name = bytes.subarray(i, i + len).toString()
        i += len
        const kind = bytes[i++]
        const index = read()
        if (kind === 0) names[index] = name
    }
}

function instrument() {
    const count = read()
    if (count > 65536) throw new Error("too many functions for one probe page")
    const code = [leb(count)]
    for (let fn = 0; fn < count; fn++) {
        const length = read()
        const body = i
        const end = body + length
        const locals = read()
        for (let j = 0; j < locals; j++) {
            read()
            i++
        }
        // After the local declarations, insert i32.store8(base + fn, 1).
        const mark = Buffer.concat([
            Buffer.from([0x41]), leb(base + fn, true), Buffer.from([0x41, 1, 0x3a, 0, 0]),
        ])
        code.push(leb(length + mark.length), bytes.subarray(body, i), mark, bytes.subarray(i, end))
        i = end
    }
    return Buffer.concat(code)
}

const parts = [bytes.subarray(0, i)]
while (i < bytes.length) {
    const start = i
    const section = bytes[i++]
    const size = read()
    const limit = i + size
    if (section === 7) exportsByIndex()
    if (section === 10) {
        const code = instrument()
        if (i !== limit) throw new Error("bad code size")
        parts.push(Buffer.from([10]), leb(code.length), code)
    } else {
        parts.push(bytes.subarray(start, limit))
        i = limit
    }
}

const e = new WebAssembly.Instance(new WebAssembly.Module(Buffer.concat(parts))).exports
const offset = e.memory.grow(2) * 65536 + 65536
const mem = new Uint8Array(e.memory.buffer)
let count = 0
for (const [key, fn] of Object.entries(e)) {
    if (!key.startsWith("laser_test_")) continue
    mem[offset] = 0
    if (fn(offset) || mem[offset] !== 1) throw new Error(key)
    count++
}
const locals = fs.readdirSync(".").filter(x => x.endsWith(".lsrk")).flatMap(x =>
    [...fs.readFileSync(x, "utf8").matchAll(/^(?:pub )?fn ((?:dg_|pt_)\w+)\(/gm)].map(m => m[1]))
const missed = locals.filter(fn => {
    const index = names.indexOf("laser_" + fn)
    return index < 0 || !mem[base + index]
})
console.log(count, "tests", locals.length, "local implementations", missed.length, "unseen", missed)
if (!count || !locals.length || missed.length) process.exitCode = 1
