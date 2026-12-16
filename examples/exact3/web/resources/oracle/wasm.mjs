import { readFileSync } from "node:fs"
import assert from "node:assert/strict"

const {instance: {exports: k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
// Keep the probe loans above the static image. The tested byte writers
// have no arena, and leave ownership of the buffer with the caller.
const base = k.memory.buffer.byteLength
k.memory.grow(2)
const memory = Buffer.from(k.memory.buffer)
let calls = 0
function replay(name, inputs, expected, code = expected.length) {
    const fn = k["laser_web_resource_" + name]
    let data = base + 160
    let descriptor = base
    function slice(n) {
        memory.writeUInt32LE(data, descriptor)
        memory.writeUInt32LE(n, descriptor + 4)
        data += n
        descriptor += 8
        return descriptor - 8
    }
    const args = inputs.map(s => {
        if (typeof s === "number") return s
        const bytes = Buffer.from(s)
        bytes.copy(memory, data)
        return slice(bytes.length)
    })
    const start = data
    const n = code < 0 ? 8192 : code
    const dst = slice(n)
    const result = base + 144
    for (const capacity of n > 0 && code >= 0 ? [n, n-1] : [n]) {
        memory.writeUInt32LE(capacity, dst+4)
        memory.fill(165,start,start+capacity+1)
        memory.writeBigInt64LE(-100n,result)
        assert.equal(fn(...args,dst,result),0,name)
        const written = Number(memory.readBigInt64LE(result))
        assert.equal(written,capacity===n ? code : -1,name)
        if (written>=0) assert.deepEqual(memory.subarray(start,start+written),expected,name)
        assert.equal(memory[start+capacity],165)
        calls++
    }
}
const rows = file => readFileSync("oracle/"+file+".tsv","utf8").trimEnd().split("\n").map(r=>r.split("\t"))
const hex = s => Buffer.from(s,"hex")
for (const [flat,scoped,s,code,data] of rows("hooks"))
    replay("each_runtime",[hex(s),+flat,+scoped],hex(data),+code)
for (const [op,...fields] of rows("script")) {
    const expected = hex(fields.pop())
    const flags = +fields[0]
    if (op==="runtime") replay(op,[],expected)
    if (op==="template") replay(op,[0,flags],expected)
    if (op==="substitute") replay(op,[hex(fields[0]),"kind",hex(fields[1])],expected)
    if (op==="script") replay("emit",[flags&1,flags>>1&1,flags>>2&1,flags>>3&1,
        "MAX","INIT","HELP","ROWS","VIEW","FNS","TURN","ACT","RUNTIME"],expected)
}
function pack(values) {
    return Buffer.concat(values.map(v=>{
        const bytes=Buffer.from(v), len=Buffer.alloc(4)
        len.writeUInt32LE(bytes.length)
        return Buffer.concat([len,bytes])
    }))
}
for (const [kind,n,f,data] of rows("regions")) {
    const args=pack(["subject","[A]","[B]","v1",f&2?"[v1,x1]":"v1","item{3}","13"])
    replay("region",[+kind,+n,+f,args],Buffer.from(data),data.startsWith("!")?-4:data.length)
}
for (const [code,parts,value] of rows("fragments"))
    replay("fragment",[+code,pack(parts.split("|"))],Buffer.from(value))
console.log(JSON.stringify({calls}))
