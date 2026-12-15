import assert from 'node:assert/strict'
import fs from 'node:fs'
import {fileURLToPath} from 'node:url'
const source = fileURLToPath(new URL('.', import.meta.url))
const read = name => fs.readFileSync(source + name)
const {instance:{exports:k}} = await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base = k.memory.grow(24) * 65536
const mem = Buffer.from(k.memory.buffer)
const loans = Buffer.concat([read('grammar.bin'), read('extra.bin')])
const result = base + 64
function slice(i, offset, length) {
    const addr = base + i * 8
    mem.writeUInt32LE(base + offset, addr)
    mem.writeUInt32LE(length, addr + 4)
    return addr
}
assert(loans.length < 262144 - 128)
loans.copy(mem, base + 128)
const data = slice(0, 128, loans.length)
const dst = slice(1, 262144, 262144)
const tape = slice(2, 524288, 65536)
const pretty = slice(3, 786432, 262144)
let calls = 0
function invoke(name, ...args) {
    mem.fill(0, result, result + 8)
    assert.equal(k['laser_xcli_' + name](...args, result), 0, name)
    calls++
    return Number(mem.readBigUInt64LE(result))
}
function text(expected, name, ...args) {
    const n = invoke(name, ...args, dst)
    assert.equal(n, Buffer.byteLength(expected))
    assert.deepEqual(mem.subarray(base + 262144, base + 262144 + n), Buffer.from(expected))
}
for (const line of read('words.tsv').toString().trim().split('\n')) {
    const [f,t,word] = line.split('\t')
    text(word, 'word', +f, +t)
}
for (const line of read('cases.jsonl').toString().trim().split('\n')) {
    const [row,writes,usage,verb] = JSON.parse(line)
    assert.equal(invoke('writes', data, row), +writes)
    text(usage, 'usage', data, row)
    text(verb, 'verb', data, row)
}
text(read('top.txt'), 'top', data)
const [total, ids] = JSON.parse(read('summary.json'))
assert.equal(invoke('total_bytes', data), total)
assert.equal(invoke('parser_refusals', data, tape), ids.length)
for (const [i,id] of ids.entries()) {
    const offset = mem.readUInt32LE(base + 524288 + 4*i)
    assert.equal(loans.subarray(offset+4, offset+4+loans.readUInt32LE(offset)).toString(), id)
}
text(read('page.md'), 'page', data, tape, pretty)
console.log(calls)
