import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const heap = Number(k.__heap_base.value)
let calls = 0

// clang passes the two u32 fields of a by-value slice indirectly on wasm32.
function call(name, args, capacity, expected) {
    const required = heap + 160 + args.reduce((n, arg) => n + (arg.length ?? 0), 0) + capacity
    if (k.memory.buffer.byteLength < required) {
        k.memory.grow(Math.ceil((required - k.memory.buffer.byteLength) / 65536))
    }
    let ram = Buffer.from(k.memory.buffer)
    let ptr = heap + 96
    let at = heap
    function slice(len) {
        const d = at
        ram.writeUInt32LE(ptr, d)
        ram.writeUInt32LE(len, d + 4)
        ptr += len
        at += 8
        return d
    }
    const inputs = args.map((a,idx) => {
        if (typeof a === "number" || typeof a === "bigint") return a
        if(a.length===12 || a.length===8) ptr=(ptr+3)&~3
        a.copy(ram, ptr)
        const addr=slice(a.length)
        if ((name==="expr_read" && idx===6) || (name==="dataset_emit" && idx===2)) ram.writeUInt32LE(a.length/4,addr+4)
        return addr
    })
    const start = ptr
    const dst = slice(capacity)
    const result = heap + 48
    ram.fill(0xa5, start, ptr + 1)
    ram.writeBigInt64LE(-99n, result)
    assert.equal(k["laser_web_" + name](...inputs, dst, result), 0, name)
    ram=Buffer.from(k.memory.buffer)
    const n = Number(ram.readBigInt64LE(result))
    assert.equal(n, typeof expected === "number" ? expected : expected.length)
    if (n >= 0) assert.deepEqual(ram.subarray(start, start + n), expected)
    assert.equal(ram[ptr], 0xa5)
    calls++
}

for (const row of (readFileSync("oracle/vectors.tsv","utf8")+readFileSync("oracle/turn.tsv","utf8")).split("\n").filter(Boolean)) {
    const [op, tag, data, status, text] = row.split("\t")
    const expected = Buffer.from(text,"hex")
    const raw = Buffer.from(data,"hex")
    const a = []
    for(let ptr=0;ptr<raw.length;) {
        const end=ptr+4+raw.readUInt32LE(ptr)
        a.push(raw.subarray(ptr+4,end))
        ptr=end
    }
    const t=Number(tag)
    function compare(name,args,result=expected) {
        if (!k["laser_web_"+name]) {
            assert(process.argv[3]==="partial",name)
            return
        }
        call(name,args,result.length ?? 0,result)
        if(result.length) call(name,args,result.length-1,-1)
    }
    if(op==="turn") compare("dataset_turn",[t%256,(t>>8)&1,t>>9])
    if(op==="runtime" && (k.laser_web_dataset_guard_runtime || process.argv[3]!=="partial")){
        const args=[a[0],t%4,(t>>2)&1,t>>3,Buffer.alloc(8192),Buffer.alloc(8192)]
        if(status==="0") compare("dataset_guard_runtime",args)
        else {
            const hook=String(expected).split('"')[1]
            const reason=hook.startsWith("entry.")?-4:hook.startsWith("if(!kind)")?-5:hook.startsWith("if(resource")?-6:-7
            compare("dataset_guard_runtime",args,reason)
            compare("dataset_turn_error",[BigInt(reason)])
        }
    }
    if(op==="read"){
        const frames=t ? Buffer.from([1,0,0,0,118,1,0,0,0,120]) : Buffer.alloc(0)
        compare("expr_read",[Buffer.from(String(a[0]),"hex"),raw.subarray(a[0].length+4),frames,0,0,Buffer.alloc(16384),Buffer.alloc(12)],status==="1"? -16:expected)
    }
    if(op==="definitions") compare("dataset_definitions",[])
    if(op==="dataset"){
        if(status==="0") compare("dataset_emit",[t,raw,Buffer.alloc(8)])
        else {
            const msg=expected.toString()
            const code=msg.includes("declared data word")||msg.includes("literal name")?-6:msg.includes("lowercase")?-7:msg.includes("reserved")?-8:-5
            compare("dataset_emit",[t,raw,Buffer.alloc(8)],code)
            compare("dataset_error",[t,BigInt(code),a[0]])
        }
    }
    if(op==="scalar") compare("dataset_text",[Number(a[0])%8,Number(a[0])>>3,BigInt(tag),a[1]],status==="1"?(String(expected)==="omit"?-4:-5):expected)
    if(op==="script") compare("expr_script",a)
    if(op==="finite") compare("expr_finite_helper",[t])
    if(op==="disposition") compare("expr_disposition",[t])
    if(op==="conditional") compare("expr_conditional",a)
    if(op==="primitive") compare("expr_primitive",[t%256,t>>8,...a])
    if(op==="print") compare("expr_print",[a[0],raw.subarray(a[0].length+4)])
    if(op==="page") compare("expr_page",[t,Number(a[0])],status==="1"?-4:expected)
    if(op==="arity" && k.laser_web_expr_arity){
        if(k.memory.buffer.byteLength<heap+4) k.memory.grow(1)
        assert.equal(k.laser_web_expr_arity(t,heap),0)
        assert.equal(Buffer.from(k.memory.buffer).readUInt32LE(heap),expected[0])
        calls++
    }
    if (op !== "wire") continue
    const args = [Number(tag), Buffer.from(data,"hex").subarray(4), Number(status)]
    if (status === "1") call("number_rows", [...args.slice(0,2),0], 0, -4)
    call("number_rows", args, expected.length, expected)
    if (expected.length) call("number_rows", args, expected.length-1, -1)
}
call("number_rows",[8,Buffer.alloc(0),0],0,-3)
call("number_rows",[0,Buffer.of(255),0],0,-2)
const empty=Buffer.alloc(0), invalid=Buffer.of(0xff)
if(k.laser_web_expr_script) {
    for(let i=0;i<4;i++){
        const a=[Buffer.from("<script>(()=>{"),empty,empty,empty]
        a[i]=i?invalid:Buffer.concat([a[i],invalid])
        call("expr_script",a,64,-2)
    }
    call("expr_script",[empty,empty,empty,empty],64,-3)
    call("expr_script",[Buffer.from("a".repeat(13)+"é"),empty,empty,empty],64,-2)
}
if(k.laser_web_dataset_text) {
    call("dataset_text",[8,0,0n,empty],10,-3)
    call("dataset_text",[1,0,2n,empty],10,-3)
    call("dataset_text",[3,0,0n,invalid],10,-2)
}
if(k.laser_web_expr_print) {
    call("expr_print",[invalid,empty],8,-2)
    call("expr_print",[empty,invalid],8,-3)
    call("expr_print",[empty,Buffer.of(1,0,0,0,255)],8,-2)
    call("expr_print",[empty,Buffer.of(1,0,0,0)],8,-3)
    call("expr_primitive",[14,0,empty,empty],8,-3)
    call("expr_primitive",[15,0,invalid,empty],8,-2)
    call("expr_primitive",[15,0,empty,invalid],8,-2)
    for(let i=0;i<3;i++){
        const a=[empty,empty,empty]
        a[i]=invalid
        call("expr_conditional",a,8,-2)
    }
}
if(k.laser_web_expr_disposition) call("expr_disposition",[124],8,-3)
if(k.laser_web_dataset_emit) {
    call("dataset_emit",[0,invalid,Buffer.alloc(8)],0,-3)
    call("dataset_emit",[0,Buffer.alloc(4),Buffer.alloc(8)],0,-3)
    call("dataset_emit",[0,empty,Buffer.alloc(4)],0,-1)
}
console.log(JSON.stringify({calls,bytes:binary.length}))
