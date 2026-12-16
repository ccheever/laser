import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const heap = k.memory.buffer.byteLength
let calls = 0

// clang passes the two u32 fields of a by-value slice indirectly on wasm32.
function call(name, args, capacity, expected) {
    const required = heap + 256 + args.reduce((n, arg) => n + (arg.byteLength ?? 0), 0) + capacity
    if (k.memory.buffer.byteLength < required) {
        k.memory.grow(Math.ceil((required - k.memory.buffer.byteLength) / 65536))
    }
    let ram = Buffer.from(k.memory.buffer)
    let ptr = heap + 128
    let at = heap
    function slice(len,bytes=len) {
        const d = at
        ram.writeUInt32LE(ptr, d)
        ram.writeUInt32LE(len, d + 4)
        ptr += bytes
        at += 8
        return d
    }
    const inputs = args.map(a => {
        if (typeof a === "number") return a
        ptr=Math.ceil(ptr/8)*8
        Buffer.from(a.buffer,a.byteOffset,a.byteLength).copy(ram,ptr)
        return slice(a.length,a.byteLength)
    })
    const start = ptr
    if (capacity>0) inputs.push(slice(capacity))
    else if(typeof expected!=="number") inputs.push(slice(0))
    const result = heap + 96
    ram.fill(0xa5, start, ptr + 1)
    ram.writeBigInt64LE(-99n, result)
    assert.equal(k["laser_web_" + name](...inputs, result), 0, name)
    ram = Buffer.from(k.memory.buffer)
    const n = Number(ram.readBigInt64LE(result))
    assert.equal(n, typeof expected === "number" ? expected : expected.length)
    if (n >= 0 && typeof expected!=="number") assert.deepEqual(ram.subarray(start, start + n), expected)
    assert.equal(ram[ptr], 0xa5)
    calls++
}

for (const line of readFileSync("oracle/vectors.tsv", "utf8").split("\n").filter(Boolean)) {
    const [op, f, input, key, result] = line.split("\t")
    const s=Buffer.from(input,"hex"), arg=Buffer.from(key,"hex"), expected=Buffer.from(result,"hex")
    const args = {select:[s,arg,+f], attach:[+f], sender:[s,+f], sender_checked:[s,+f], boot:[s,+f],
        wire:[s,+f,new Uint32Array(1)]}[op]
    assert(args)
    const size=op==="select"?expected.length:Math.max(s.length,expected.length)+4096
    call(op==="wire"?"route_requests_emit":"routing_"+op,args,size,expected.toString()==="REFUSE"?-3:op==="sender_checked"&&expected.toString()==="PANIC"?-11:expected)
}

for (const line of readFileSync("oracle/fixture.jsonl","utf8").trim().split("\n")) {
    const [op,words,text,arg,a,b]=JSON.parse(line)
    if (op==="path") {
        call("routing_path",[Buffer.from(words)],0,Number(text))
    } else if (op==="js") {
        const expected=Buffer.from(a)
        call("routing_js",[Uint32Array.from(words),Buffer.from(text),arg],expected.length,expected)
    } else {
        assert.equal(op,"gate")
        call("routing_decide",[Uint32Array.from(words),Buffer.from(text),Buffer.from(arg),Number(a!==null),
            Uint32Array.from(a??[]),new Uint32Array(0),new Uint32Array(words.length/4)],0,b)
    }
}
for (const line of readFileSync("oracle/manifests.jsonl", "utf8").trimEnd().split("\n")) {
    const {pattern, document} = JSON.parse(line)
    const expected = Buffer.from(line)
    call("routing_manifest", [0, 0, Buffer.from(pattern), Buffer.from(document), Buffer.alloc(0)],
        expected.length, expected)
}
if (["private","extended"].includes(process.argv[3])) {
    for (const line of readFileSync("oracle/options.tsv","utf8").trimEnd().split("\n")) {
        const [op,f,result]=line.split("\t")
        const parts=op==="startup"?["true","refused"]:["HREF","TX"]
        call("routing_"+op,[+f,...parts.map(x=>Buffer.from(x))],4096,Buffer.from(result,"hex"))
    }
}
console.log(calls)
if(process.argv[3]==="private") {
    assert.equal(k.laser_web_routing_private(heap),0)
    assert.equal(Buffer.from(k.memory.buffer).readUInt32LE(heap),0)
}
