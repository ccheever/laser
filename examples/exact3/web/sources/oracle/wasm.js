const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleBytes = fs.readFileSync(process.argv[2])
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const base = e.__heap_base.value
e.memory.grow(2)
const bytes = Buffer.from(e.memory.buffer)
const dst = base + 64
const src = dst + 65536
function slice(descriptor, start, len) {
    bytes.writeUInt32LE(start, descriptor)
    bytes.writeUInt32LE(len, descriptor + 4)
    return descriptor
}
const to = slice(base+8,dst,65536)
let count=0
for (const line of fs.readFileSync('oracle/carrier.tsv','utf8').trimEnd().split('\n')) {
    const [tag,msg]=line.split('\t')
    assert.equal(e.laser_web_sources_carrier(+tag,base),0)
    assert.equal(bytes.readInt32LE(base),msg?1:0)
    count++
}
for (const line of fs.readFileSync('oracle/pages.tsv','utf8').trim().split('\n')) {
    const [op,keyed,app,raw,expected]=line.split('\t')
    const input=Buffer.from(raw,'hex')
    const want=Buffer.from(expected.slice(1),'hex')
    input.copy(bytes,src)
    const from=slice(base+16,src,input.length)
    const args=op==='helpers'?[+app]:op==='members'?[from,+app]:[from,+keyed,+app]
    const fn=e['laser_web_sources_'+(op==='helpers'?'page_helpers':op)]
    assert.equal(fn(...args,to,base),0)
    const n=bytes.readBigInt64LE(base)
    if (expected.startsWith('-')) {
        assert(n<0n)
        assert.equal(e.laser_web_sources_error(n,to,base),0)
    }
    assert.equal(Number(bytes.readBigInt64LE(base)),want.length)
    assert(bytes.subarray(dst,dst+want.length).equals(want))
    count++
}
console.log(count)
