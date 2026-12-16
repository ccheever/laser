import {readFileSync,readdirSync} from "node:fs"
import assert from "node:assert/strict"

const binary = readFileSync(process.argv[2])
const {instance: {exports: k}} = await WebAssembly.instantiate(binary)
const heap = Number(k.__heap_base.value)
let calls = 0

// clang passes the two u32 fields of a by-value slice indirectly on wasm32.
function call(name, args, capacity, expected, helperBits, flags) {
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
        ptr=(ptr+3)&~3
        a.copy(ram, ptr)
        const addr=slice(a.length)
        if ((name==="expressions_piece" && idx===6) || (name==="dataset_program" && (idx===9 || idx===10)) || (name==="dataset_collect" && (idx===3 || idx===4)) || (name==="expr_finish" && idx===6) || (name==="expr_merge" && idx===8) || (name==="expr_read" && idx===6) || (name==="dataset_emit" && idx===2) || ((name==="dataset_constant" || name==="expr_arguments") && idx===4)) ram.writeUInt32LE(a.length/4,addr+4)
        return addr
    })
    const start = ptr
    const dst = slice(capacity)
    const result = heap + 80
    ram.fill(0xa5, start, ptr + 1)
    ram.writeBigInt64LE(-99n, result)
    assert.equal(k["laser_web_" + name](...inputs, dst, result), 0, name)
    ram=Buffer.from(k.memory.buffer)
    const n = Number(ram.readBigInt64LE(result))
    assert.equal(n, typeof expected === "number" ? expected : expected.length)
    if (n >= 0) assert.deepEqual(ram.subarray(start, start + n), expected)
    assert.equal(ram[ptr], 0xa5)
    if (flags!==undefined) assert.equal(ram.readUInt32LE(ram.readUInt32LE(inputs[6])+4),flags)
    if (helperBits!==undefined) assert.equal(ram.readUInt32LE(ram.readUInt32LE(inputs[6])),helperBits)
    calls++
    if(name==="expr_merge" && n>=0)return Array.from(new Uint32Array(k.memory.buffer,ram.readUInt32LE(inputs[8]),3))
    if(name==="expressions_piece")return [ram.readUInt32LE(ram.readUInt32LE(inputs[6])),ram.readUInt32LE(ram.readUInt32LE(inputs[6])+4)]
    if(name==="dataset_collect" || name==="dataset_program")return inputs.map(addr=>ram.readUInt32LE(addr))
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
    if(op==="stepped") compare("expr_page_call",[t,raw])
    if(op==="status" && k.laser_web_dataset_status) {
        const code=Buffer.from(a[0].toString(),"hex")
        const ram=Buffer.from(k.memory.buffer)
        code.copy(ram,heap+32)
        ram.writeUInt32LE(heap+32,heap)
        ram.writeUInt32LE(code.length,heap+4)
        assert.equal(k.laser_web_dataset_status(heap,heap+16),0)
        assert.equal(ram[heap+16],Number(expected))
        if(Number(expected)===1 && code[0]===50){
            assert.equal(code[5],31)
            ram[heap+32+6]^=1
            assert.equal(k.laser_web_dataset_status(heap,heap+16),0)
            assert.equal(ram[heap+16],0)
            ram[heap+32+6]^=1
            calls++
            for(const [at,change] of [[11,36],[20,29]]) {
                ram[heap+32+at]=change
                assert.equal(k.laser_web_dataset_status(heap,heap+16),0)
                assert.equal(ram[heap+16],0)
                ram[heap+32+at]=code[at]
                calls++
            }
            ram[heap+32+code.length]=40
            for(const len of [code.length-1,code.length+1]) {
                ram.writeUInt32LE(len,heap+4)
                assert.equal(k.laser_web_dataset_status(heap,heap+16),0)
                assert.equal(ram[heap+16],0)
                calls++
            }
            ram.writeUInt32LE(code.length,heap+4)
        }
        assert.equal(k.laser_web_dataset_reads(heap,heap+16),0)
        assert.equal(ram.readBigInt64LE(heap+16),3n)
        calls+=2
    }
    if(op==="arguments") compare("expr_arguments",[0,(a.length-1)/3,a[0],raw.subarray(a[0].length+4),Buffer.alloc(4)])
    if(op==="constant") {
        const args=[t,0,a[0],Buffer.alloc(a[0].length),Buffer.alloc(8)]
        const code=expected.toString()==="live"?-9:expected.includes("reserved")?-8:-5
        compare("dataset_constant",args,status==="1"?code:expected)
    }
    if(op==="scope") compare("expr_scope",[t%16,(t>>4)%16,(t>>8)%256,t>>16,raw],status==="1"?-4:expected)
    if(op==="policy") {
        if(k.laser_web_dataset_runtime) {
            assert.equal(k.laser_web_dataset_runtime(t%256,(t>>8)%256,heap),0)
            assert.equal(Buffer.from(k.memory.buffer)[heap],expected[0]&1,"runtime "+t)
            calls++
        }
        compare("expr_policy",[t%256,(t>>8)%256,t>>16])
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
    if(op==="group") compare("expr_read",[Buffer.from(String(a[0]),"hex"),raw.subarray(a[0].length+4),Buffer.alloc(0),t,0,Buffer.alloc(1024),Buffer.alloc(12)])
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
    if(op==="merge" && k.laser_web_expr_merge) {
        const args=[...a,0,t&7,(t>>3)&7,t>>6,Buffer.alloc(12)]
        const js=expected.subarray(3)
        assert.deepEqual(call("expr_merge",args,js.length,js),Array.from(expected.subarray(0,3)))
        if(js.length) call("expr_merge",args,js.length-1,-1)
    }
    if(op==="literal") compare("expr_literal",[Number(a[0])%8,Number(a[0])>>3,BigInt(tag),a[1]],status==="1"?-4:expected)
    if(op==="scalar") compare("dataset_text",[Number(a[0])%8,Number(a[0])>>3,BigInt(tag),a[1]],status==="1"?(String(expected)==="omit"?-4:-5):expected)
    if(op==="outer" && k.laser_web_expr_outer_reads) {
        const mem=Buffer.from(k.memory.buffer)
        for (const [i,v] of [heap+24,a.length,heap+40,4].entries())mem.writeUInt32LE(v,heap+i*4)
        a.forEach((v,i)=>mem.writeUInt32LE(Number(v),heap+24+i*4))
        const want=expected.length?String(expected).split(",").map(Number):[]
        assert.equal(k.laser_web_expr_outer_reads(heap,t%256,(t>>8)%256,t>>16,heap+8,heap+16),0)
        assert.equal(mem.readBigInt64LE(heap+16),BigInt(want.length/2))
        want.forEach((v,i)=>assert.equal(mem.readUInt32LE(heap+40+i*4),v))
        calls++
    }
    if(op==="reads" && k.laser_web_dataset_reads) {
        const mem=Buffer.from(k.memory.buffer)
        const data=Buffer.from(String(a[0]),"hex")
        data.copy(mem,heap+32)
        mem.writeUInt32LE(heap+32,heap)
        mem.writeUInt32LE(data.length,heap+4)
        assert.equal(k.laser_web_dataset_reads(heap,heap+16),0)
        assert.equal(mem.readBigInt64LE(heap+16),BigInt(String(expected)))
        calls++
    }
    if(op==="invalid_policy") compare("expr_policy",[t%256,t>>8,0],-3)
    if(op==="insert")compare("expr_script",a,status==="0"?expected:String(expected)==="boundary"?-2:-3)
    if(k.laser_web_expressions_piece && op==="wire"){
        const params=[0,t,0,1,1,a[0],Buffer.alloc(8)]
        const meta=call("expressions_piece",params,expected.length,status==="1"?-4:expected)
        if(status==="0"){
            assert.deepEqual(meta,[a[0].length,+(t%4===3)])
            if(expected.length)call("expressions_piece",params,expected.length-1,-1)
        }
    }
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
if(k.laser_web_expressions_piece){
    function piece(mode,flags,state,first,last,s,want,off,next) {
        const result=typeof want==="number"?want:Buffer.from(want)
        const meta=call("expressions_piece",[mode,flags,state,first,last,Buffer.from(s),Buffer.alloc(8)],result.length??512,result)
        if(off!==undefined)assert.deepEqual(meta,[off,next])
    }
    piece(1,0,0,1,1,"1234567890123é",-2)
    piece(1,0,0,1,1,"1234567890123",-3)
    piece(1,0,0,1,1,"<script>(()=>{","<script>(()=>{",14,1)
    piece(1,0,0,1,0,"<script>(()=>{𐐀","<script>(()=>{",14,1)
    for(let i=1;i<=4;i++){
        piece(1,0,i,0,0,"é","é",2,i)
        piece(1,0,i,0,1,"","",0,i+1)
    }
    piece(1,0,5,0,1,"",-3)
    piece(0,8,0,1,1,"",-3)
    piece(0,7,2,0,1,"x",-3)
    piece(0,7,1,0,1,"row.decode(parsed)",-4)
    piece(0,7,1,0,1,"tail","tail",4,1)
    piece(0,7,0,0,0,"row.decode(parsed)","$retain(row.value,row.decode(parsed))",18,1)
    piece(0,7,0,0,0,"row.decode(parsed",-3)
    piece(0,7,0,0,0,".é"+"x".repeat(16),".",1,0)
    piece(0,7,0,0,0,".é"+"x".repeat(17),".é",3,0)
    piece(0,7,0,0,0,invalid,-2)
    call("expressions_piece",[0,7,0,1,1,empty,Buffer.alloc(4)],0,-1)
}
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
if(k.laser_web_expr_arguments) {
    call("expr_arguments",[1,2,Buffer.from("go();"),empty,Buffer.alloc(4)],64,Buffer.from("const p0=e.args[0];const p1=e.args[1];go();"))
    call("expr_arguments",[1,1,empty,empty,Buffer.alloc(4)],0,-1)
    call("expr_arguments",[0,1,empty,empty,Buffer.alloc(4)],2,-3)
    call("expr_arguments",[0,0,invalid,empty,Buffer.alloc(4)],2,-2)
    call("expr_arguments",[0,0,empty,empty,empty],0,-1)
}
if(k.laser_web_dataset_reads) {
    const ram=Buffer.from(k.memory.buffer)
    for(const [hex,n] of [["2b0000000028",3n],["28",0n],["2b000000",-3n],["0600000000",1n]]) {
        const bytes=Buffer.from(hex,"hex")
        bytes.copy(ram,heap+32)
        ram.writeUInt32LE(heap+32,heap)
        ram.writeUInt32LE(bytes.length,heap+4)
        assert.equal(k.laser_web_dataset_reads(heap,heap+16),0)
        assert.equal(ram.readBigInt64LE(heap+16),n)
        calls++
    }
}
if(k.laser_web_expr_scope) {
    const names=Buffer.alloc(16)
    for(const [flags,text] of [[1,"items[1],items[0]"],[3,"items[1],indices[1],items[0],indices[0]"]]){
        call("expr_scope",[2,flags,0,0,names],text.length,Buffer.from(text))
        for(let cap=0;cap<text.length;cap++) call("expr_scope",[2,flags,0,0,names],cap,-1)
    }
    call("expr_policy",[33,62,0],1,Buffer.from([12]))
    call("expr_policy",[33,63,0],1,-3)
    call("expr_policy",[61,0,0],1,-3)
    call("expr_policy",[60,0,0],0,-1)
    call("expr_scope",[3,12,0,17,empty],64,Buffer.from("(routeLocal(17,k).value)"))
    call("expr_scope",[3,8,0,17,empty],64,Buffer.from("s17"))
    call("expr_scope",[1,0,1,0,empty],64,-3)
    call("expr_scope",[4,1,0,0,empty],64,Buffer.from("indices[0]"))
    const ram=Buffer.from(k.memory.buffer)
    const w=(i,v)=>ram.writeUInt32LE(v,heap+4*i)
    w(0,heap+32); w(1,4); w(2,heap+48); w(3,4)
    for (const [i,x] of [7,8,0,11].entries()) w(8+i,x)
    assert.equal(k.laser_web_expr_outer_reads(heap,1,2,1,heap+8,heap+16),0)
    assert.equal(ram.readBigInt64LE(heap+16),2n)
    assert.deepEqual([12,13,14,15].map(i=>ram.readUInt32LE(heap+4*i)),[7,11,7,8])
    for(const [shift,depth,flat,n] of [[1,2,0,0n],[1,3,1,0n],[4,0,1,0n],[5,0,1,-3n]]) {
        assert.equal(k.laser_web_expr_outer_reads(heap,shift,depth,flat,heap+8,heap+16),0)
        assert.equal(ram.readBigInt64LE(heap+16),n)
        calls++
    }
    w(3,3)
    assert.equal(k.laser_web_expr_outer_reads(heap,1,2,1,heap+8,heap+16),0)
    assert.equal(ram.readBigInt64LE(heap+16),-1n)
    calls+=2
}
if(k.laser_web_expr_literal) {
    call("expr_literal",[8,0,0n,empty],0,-3)
    call("expr_literal",[7,0,0n,empty],0,-4)
    call("expr_literal",[3,0,0n,invalid],0,-2)
    call("expr_literal",[8,0,0n,invalid],0,-3)
    for(const [a,b] of [[8,7],[7,8]])call("expr_merge",[empty,empty,empty,empty,0,a,b,0,Buffer.alloc(12)],0,-3)
}
if(k.laser_web_dataset_constant) {
    call("dataset_constant",[0,1,Buffer.from("{}"),empty,Buffer.alloc(8)],0,-9)
    call("dataset_constant",[0,0,invalid,empty,Buffer.alloc(8)],0,-2)
    call("dataset_constant",[0,0,Buffer.from('{"a":"b"}'),empty,Buffer.alloc(8)],0,-1)
}
if(process.env.EXPR_FILE==="expr.lsrk")assert(k.laser_web_expressions_reader_probe)
if(k.laser_web_expr_read) {
    for(const word of ["","A","é","𐐀","a🙂b"]){
        const facts=Buffer.alloc(4+Buffer.byteLength(word))
        facts.writeUInt32LE(facts.length-4)
        facts.write(word,4)
        const code=Buffer.from("0200000000210228","hex")
        const value=Buffer.from(String(word.length))
        call("expr_read",[code,facts,empty,0,0,Buffer.alloc(128),Buffer.alloc(12)],value.length,value)
    }
    function read(code,flags,want,bits,resultFlags) {
        const expected=typeof want==="number"?want:Buffer.from(want)
        call("expr_read",[Buffer.from(code),empty,empty,flags,0,Buffer.alloc(256),Buffer.alloc(12)],expected.length??0,expected,bits,resultFlags)
    }
    for(const [op,js,bits] of [[44,"mutations[5].pending",1],[51,"(mutations[5].failure!==null)",1],
        [52,"mutations[5].failure",4],[43,"resources[5].pending",1],[45,"resources[5].failed",1],
        [50,"resources[5].failure",14]])read([op,5,0,0,0,40],0,js,0,bits)
    for(const [op,key] of [[53,"current"],[56,"hasMore"],[57,"capped"],[58,"pendingMore"],[59,"failedMore"],[60,"failureMore"]]){
        read([op,5,0,0,0,40],4,"resources[5]."+key,0,op===60?14:1)
    }
    read([53,5,0,0,0,40],0,-25)
    read([9,0,0,33,31,40],0,"elementGeometry(p0,typeof k==='undefined'?null:k,false)",0)
    read([9,0,0,33,32,40],0,"elementGeometry(p0,typeof k==='undefined'?null:k,true)",0)
    read([33,0,40],8,"$clockAt",0,1)
    read([9,0,0,33,57,40],0,"$range(p0)",32,0)
    read([9,0,0,9,1,0,33,39,40],0,"p0.concat(p1)",undefined,0)
    read([9,0,0,33,58,40],0,"p0.flat()",undefined,0)
    read([1,1,1,0,21,40],0,"(true===false)",0,1)
    read([9,0,0,9,1,0,21,40],0,"(equal(p0,p1))",1,1)
    // The false arm binds one additional local, despite equal stack height.
    read([1,1,30,13,0,0,0,4,29,16,0,0,0,4,37,3,40],0,-12)
    call("expr_read",[Buffer.of(7,0,0,0,0,40),Buffer.of(3,0,0,0,0,112,48),empty,
        0,0,Buffer.alloc(2),Buffer.alloc(12)],2,Buffer.from("p0"),0,0)
    // Opening parenthesis fits, but the next operand copy cannot fit.
    call("expr_read",[Buffer.of(1,1,27,40),empty,empty,0,0,Buffer.alloc(6),Buffer.alloc(12)],0,-1)
    if(k.laser_web_expressions_reader_probe){
        assert.equal(k.laser_web_expressions_reader_probe(heap),0)
        assert.equal(Buffer.from(k.memory.buffer)[heap],1)
        calls++
    }
    read([0],0,-3)
    read([255],0,-3)
    read([36],0,-10)
    read([39],0,-12)
    read([29,0,0,0,0],0,-13)
    read([3,5,5],0,-14)
    read([],0,-27)
}
if(k.laser_web_dataset_guard_runtime) call("dataset_guard_runtime",[invalid,0,0,0,empty,empty],0,-2)
if(k.laser_web_dataset_emit) {
    call("dataset_emit",[0,invalid,Buffer.alloc(8)],0,-3)
    call("dataset_emit",[0,Buffer.alloc(4),Buffer.alloc(8)],0,-3)
    call("dataset_emit",[0,empty,Buffer.alloc(4)],0,-1)
}
// Test the numeric descriptors and the output marks as well as the returned count.
if(k.laser_web_expr_frames){
    if(k.memory.buffer.byteLength<heap+4096) k.memory.grow(1)
    function invoke(name,args,want,u32=false) {
        let mem=Buffer.from(k.memory.buffer)
        let pos=heap+128
        const params=args.map((a,i)=>{
            if(typeof a==="number") return a
            const ptr=heap+i*8
            mem.writeUInt32LE(pos,ptr)
            mem.writeUInt32LE(a.length,ptr+4)
            if(Buffer.isBuffer(a)){
                a.copy(mem,pos)
                pos=(pos+a.length+3)&~3
            } else for(const x of a){mem.writeUInt32LE(x,pos);pos+=4}
            return ptr
        })
        assert.equal(k['laser_web_'+name](...params,heap+96),0,name)
        mem=Buffer.from(k.memory.buffer)
        assert.equal(u32?mem.readUInt32LE(heap+96):Number(mem.readBigInt64LE(heap+96)),want,name+': '+JSON.stringify(args))
        calls++
        return n=>mem.readUInt32LE(params[n])
    }
    const json=Buffer.from('{"z":"old","a":"v","z":"\\u0041"}')
    const input=Buffer.alloc(json.length)
    const pairs=invoke("dataset_pairs",[json,input,Array(8).fill(0)],2)
    const bytes=Buffer.from(k.memory.buffer)
    const marks=new Uint32Array(k.memory.buffer,pairs(2),8)
    const values=[0,2,4,6].map(i=>bytes.subarray(pairs(1)+marks[i],pairs(1)+marks[i]+marks[i+1]).toString())
    assert.deepEqual(values,["a","v","z","A"])
    invoke("dataset_pairs",[json,input,Array(7).fill(0)],-1)
    invoke("dataset_pairs",[json,empty,Array(8).fill(0)],-1)
    invoke("dataset_pairs",[invalid,input,[]],-2)
    invoke("dataset_pairs",[Buffer.from('{"a":1}'),input,[]],-9)
    invoke("dataset_pairs",[Buffer.from('{}'),empty,[]],0)
    const r=[0,0,0,0,1,0,0,2,0,0,0,3,0,0,0,2]
    for(const [shift,mode,target,want] of [[0,0,2,0],[1,0,2,2],[2,0,3,-4],[3,0,0,3],[0,1,2,1],
        [1,1,2,0],[0,2,3,1],[2,2,3,0],[1,3,0,3],[1,3,2,0],[4,1,2,-3],[1,1,0,-3],[0,4,0,-3]]){
        invoke("expr_frames",[r,1,3,shift,mode,target],want)
    }
    invoke("expr_frames",[[1,0,0,2,2,0,0,2],0,2,0,1,2],0)
    invoke("expr_frames",[[0,0,0,0],1,1,0,0,0],-3)
    invoke("expr_frames",[[0,0,0],0,1,0,0,0],-3)
    const facts=[0,0,0,0,0,0,0,9,1,0,0,0,0,0,0,3]
    const code=Buffer.of(4,40)
    const ptr=invoke("expr_errors",[code,facts,[0,0,0,0]],2)(2)
    assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,ptr,4)),[9,0,3,0])
    invoke("expr_errors",[code,facts,[0,0,0]],-1)
    invoke("expr_errors",[code,facts.slice(0,8),[]],-1)
    invoke("expr_errors",[code,facts.slice(1),[]],-3)
    invoke("expr_errors",[empty,facts,[]],-3)
    invoke("expr_errors",[code,[],[]],-3)
    invoke("expr_errors",[Buffer.of(255),facts,[]],-3)
    invoke("expr_errors",[code,Array(16).fill(0),[]],-3)
    invoke("expr_schedule",[64,[]],-3)
    invoke("expr_schedule",[63,[0,0]],-3)
    invoke("expr_schedule",[63,[61,0,0]],-3)
    invoke("expr_schedule",[63,[60,0,4]],-3)
    invoke("expr_schedule",[0,[]],0)
    invoke("expr_schedule",[16,[2,0,0,40,0,0]],32)
    invoke("expr_schedule",[16,[3,0,0,40,0,0]],0)
    invoke("expr_schedule",[1,[33,63,0]],1)
    invoke("expr_schedule",[16,[4,0,0,36,0,0,40,0,0]],32)
    invoke("expr_schedule",[1,[48,0,0,33,28,0]],27)
    invoke("expr_schedule",[50,[34,0,2,28,0,0]],5)
    invoke("expr_schedule",[54,[34,0,2,28,0,0]],0)
    invoke("expr_schedule",[10,[18,0,0]],1)
    invoke("expr_schedule",[10,[7,0,0]],0)
    invoke("expr_schedule",[10,[7,0,1]],1)
    for(const [s,n,c,j,body,top,text] of [
        [0,0,1,0,"refresh();","","unclosed resource branch"],
        [0,1,0,1,"","x","unclosed resource branch"],
        [0,0,0,0,"","","resource expression result"],
        [0,2,0,0,"","x","resource expression result"],
        [0,1,0,0,"","x","x"],[32,0,0,0,"","",""],
        [0,0,0,0,"a();","","a();"],
        [0,1,0,0,"a();","v","resource expression result"],
        [1,1,0,0,"a();","v","(()=>{a();return v;})()"],
        [5,0,0,0,"a();","","const $stores=[];a();for(const $store of $stores)$store();"]]){
        const args=[s,n,c,j,Buffer.from(body),Buffer.from(top),Buffer.alloc(4)]
        call("expr_finish",args,text.length,Buffer.from(text))
        if(text.length)call("expr_finish",args,text.length-1,-1)
    }
    call("expr_finish",[64,0,0,0,empty,empty,Buffer.alloc(4)],0,-3)
    call("expr_finish",[0,0,0,0,empty,invalid,Buffer.alloc(4)],0,-2)
    call("expr_finish",[0,0,0,0,invalid,empty,Buffer.alloc(4)],0,-2)
    call("expr_finish",[0,0,0,0,empty,empty,empty],0,-1)
    const body=Buffer.from("070000000007000000002a0000000006000000002b00000000","hex")
    const ranges=[0,5,5,10,15,5,20,5]
    invoke("dataset_walk",[empty,[],0,0,[0],0,empty],0)
    invoke("dataset_walk",[Buffer.of(43,0,0,0,0),[0,5],1,0,[1,1],0,Buffer.alloc(1)],3)
    invoke("dataset_walk",[Buffer.of(7,0,0,0,0),[0,5,5,0],1,1,[2],0,Buffer.alloc(2)],0)
    for(const flag of [0,1]){
        const off=invoke("dataset_walk",[body,ranges,1,1,[2,3],flag,Buffer.alloc(4)],1+2*flag)(6)
        assert.deepEqual(Array.from(new Uint8Array(k.memory.buffer,off,4)),[1,1,1,flag])
    }
    invoke("dataset_walk",[body,ranges,1,1,[2,3],1,Buffer.alloc(3)],-1)
    for(const [rows,n,d,rr] of [[[],1,0,[1]],[ranges,0,5,[5]],[ranges,1,1,[]],[ranges,1,1,[1]],
        [ranges,1,1,[2,5]],[ranges,1,1,[2,3,2]],[ranges,1,1,[2]],[ranges,1,0,[1]],[ranges,1,1,[2,4]],
        [[0,26],1,0,[1]],[[26,0],1,0,[1]],[[0,1],1,0,[1]],[[0],0,0,[0]]]){
        invoke("dataset_walk",[body,rows,n,d,rr,1,Buffer.alloc(4)],-3)
    }
    for(const [i,key] of ["name","exact-selection-color","exact-selection-background","exact-scrollbar-color"].entries()){
        invoke("dataset_color",[Buffer.from(key)],i,true)
        const name=Buffer.from("data-"+key)
        invoke("dataset_color_value",[name,Buffer.of(2,7,0,0,0)],i?7:-4)
        invoke("dataset_color_value",[name,Buffer.of(2,7,0,0,0,40)],i?-5:-4)
    }
}
if (k.laser_web_dataset_collect) {
    const sizeCode=Buffer.from("0200000000020100000021022e0100000028","hex")
    const sizeFacts=Buffer.concat([Buffer.of(23,0,0,0),Buffer.from("exact-slider-thumb-size"),Buffer.of(1,0,0,0,65)])
    const sizeResult=call("dataset_program",[sizeCode,sizeFacts,empty,0,0,Buffer.of(0),
        Buffer.alloc(512),Buffer.alloc(512),Buffer.alloc(4096),Buffer.alloc(32),Buffer.alloc(16)],
        128,Buffer.from('({"data-exact-slider-thumb-size":"1"})'))
    assert.equal(Buffer.from(k.memory.buffer).readUInt32LE(sizeResult[10]+8),2)
    const corpus=readFileSync("oracle/paint.tsv","utf8").trimEnd().split("\n")
    const original=corpus.filter(x=>x.startsWith("paint\t")).values()
    const rows=corpus.concat(readFileSync("oracle/program.tsv","utf8").trimEnd().split("\n")).values()
    for (const line of rows) {
        const [kind,count,data,status,text]=line.split("\t")
        assert(["paint","program"].includes(kind))
        const plan=kind==="program"
        const fields=Buffer.from(plan?original.next().value.split("\t")[2]:data,"hex")
        const expected=Buffer.from(text,"hex")
        const parts=[]
        for(let p=0;p<fields.length;) {
            const end=p+4+fields.readUInt32LE(p)
            parts.push(fields.subarray(p+4,end))
            p=end
        }
        const args=[fields,Buffer.alloc(parts.length/3),Buffer.alloc(8192),Buffer.alloc(128),Buffer.alloc(16)]
        const failure=expected.toString().startsWith("invalid ")?-10:expected.includes("reserved")?-8:-5
        function exercise(params,cap,want) {
            if(!plan) return call("dataset_collect",params,cap,want)
            const input=Buffer.from(data,"hex")
            const stop=4+input.readUInt32LE(0)
            const code=Buffer.from(input.toString("ascii",4,stop),"hex")
            const program=[code,input.subarray(stop),empty,0,0,params[1],Buffer.alloc(1024),Buffer.alloc(1024),...params.slice(2)]
            return call("dataset_program",program,cap,want).slice(6)
        }
        const ptr=exercise(args,512,status==="1"?failure:expected)
        const ram=Buffer.from(k.memory.buffer)
        const meta=Array.from(new Uint32Array(k.memory.buffer,ptr[4],4))
        assert.equal(meta[2],Number(count))
        for(let i=0;i<meta[2];i++) {
            const [rule,,,err,bytes]=rows.next().value.split("\t")
            assert.equal(rule,"rule")
            assert.equal(err,"0")
            const start=ptr[2]+ram.readUInt32LE(ptr[3]+8*i)
            const end=start+ram.readUInt32LE(ptr[3]+8*i+4)
            assert.deepEqual(ram.subarray(start,end),Buffer.from(bytes,"hex"))
        }
        if(status==="1"){
            if (failure===-10) call("edits_invalid",[meta[3]],expected.length,expected)
            else call("dataset_error",[0,BigInt(failure),parts[3*meta[1]]],expected.length,expected)
        } else {
            exercise(args,expected.length-1,-1)
            if(meta[2]){
                exercise([...args.slice(0,2),empty,...args.slice(3)],512,-1)
                exercise([...args.slice(0,3),Buffer.alloc(8*meta[2]-4),args[4]],512,-1)
            }
        }
    }
    const one=Buffer.from("0100000061010000003000000000","hex")
    for(const [fields,parsed,code] of [[invalid,empty,-3],[one,empty,-3],[one,Buffer.of(2),-3],[empty,Buffer.of(0),-3]]) {
        call("dataset_collect",[fields,parsed,empty,empty,Buffer.alloc(16)],512,code)
    }
    call("dataset_collect",[empty,empty,empty,empty,Buffer.alloc(12)],512,-1)
}
if(k.laser_web_dataset_plan) {
    const none=0xffffffff
    const one=[9,0,0,0,0,0,0]
    const node=[0,none,none,0,0,1,0,0]
    const slot="060000000028", pending="2b0000000028", simple="28"
    // Packed offsets and lengths for the lead's shared code pool.
    const span=(offset,width)=>offset*4294967296+width
    function plan(mode,expected,opts={}) {
        const {data=slot,nodes=[],regions=[],arms=[],bindings=[],handlers=[],actions=[],baked=[],
            derives=[],args=[],pages=[],resources=one,init=[],given=[],router=0,
            roots=32,ranges=16,ends=8,stack=32,dst=128}=opts
        const list=[mode,11,router,Buffer.from(data,"hex"),nodes,regions,arms,bindings,handlers,
            actions,baked,derives,args,pages,resources,init,given,roots,ranges,ends,stack,dst]
        const mem=Buffer.from(k.memory.buffer)
        let pos=heap+256
        const params=list.map((a,i)=>{
            if(i<3)return a
            const width=i===3?1:i<11||i===14||i===19?4:8
            const ptr=heap+i*8
            const n=typeof a==="number"?a:a.length
            mem.writeUInt32LE(pos,ptr)
            mem.writeUInt32LE(n,ptr+4)
            for(let j=0;j<n;j++){
                const x=typeof a==="number"?0:a[j]
                if(width===8)mem.writeBigUInt64LE(BigInt(x),pos)
                else if(width===4)mem.writeUInt32LE(x,pos)
                else mem[pos]=x
                pos+=width
            }
            pos=(pos+7)&~7
            return ptr
        })
        const label=JSON.stringify({mode,...opts})
        assert.equal(k.laser_web_dataset_plan(...params,heap+192),0,label)
        const out=Buffer.from(k.memory.buffer)
        assert.equal(Number(out.readBigInt64LE(heap+192)),expected,label)
        calls++
        return i=>Number(out.readBigUInt64LE(out.readUInt32LE(params[21])+i*8))
    }
    for(const key of ["exact-selection-color","exact-selection-background","exact-scrollbar-color","exact-scrollbar-colors"]){
        const mem=Buffer.from(k.memory.buffer)
        const pool=Buffer.from(" "+key+"x")
        pool.copy(mem,heap+128)
        for(const [hex,want] of [["0200000000",true],["28020000000028",true],["0201000000",false],["02000000",false],["28",false]]) {
            const stream=Buffer.from(hex,"hex")
            stream.copy(mem,heap+64)
            for(const [i,n] of [heap+64,stream.length,heap+96,2,heap+128,pool.length].entries())mem.writeUInt32LE(n,heap+i*4)
            mem.writeUInt32LE(1,heap+96)
            mem.writeUInt32LE(key.length,heap+100)
            assert.equal(k.laser_web_dataset_has_colors(heap,heap+8,heap+16,heap+24),0)
            assert.equal(mem[heap+24],Number(want && !key.endsWith("colors")))
            calls++
        }
    }
    const bind={nodes:node,bindings:[0,11,0,6,0]}
    plan(1,1,bind)
    plan(1,1,{...bind,resources:[...one,...one]})
    plan(1,0,{derives:[6]})
    plan(1,-3,{...bind,bindings:[0,11,0,7,0],roots:0})
    plan(2,-3,{...bind,bindings:[0,11,7,0,0]})
    plan(2,-3,{...bind,bindings:[0,11,0,7,0]})
    for(const change of [{router:1},{resources:[]},{bindings:[1,11,0,6,0]},{bindings:[0,12,0,6,0]}])
        plan(1,0,{...bind,...change})
    plan(1,-1,{...bind,roots:0})
    plan(1,-3,{...bind,nodes:node.slice(1)})
    plan(1,-3,{...bind,bindings:[0,11,0,7,0]})
    plan(1,-3,{...bind,bindings:[0,11,7,0,0]})
    plan(1,1,{...bind,roots:1,stack:1,dst:12})
    const nested={...bind,nodes:[0,none,0,0,0,0,0,0,0,0,none,0,0,1,0,0],arms:[0,0],
        regions:[0,none,none,0,0,0,0,0,0,2]}
    plan(1,1,{...nested,baked:[0]})
    plan(1,0,{...nested,baked:[1]})
    plan(1,-3,nested)
    plan(2,2,{...bind,data:pending})
    plan(2,0,{...bind,data:"2b00000000210428",bindings:[0,11,0,8,0]})
    plan(2,2,{...bind,data:"2b00000000210428",bindings:[0,12,0,8,0]})
    plan(2,0,{...bind,data:pending,resources:[]})
    plan(2,0,{...bind,data:pending,resources:[...one,...one]})
    plan(2,1,{resources:[...one,3,0,0,0,1,0,0]})
    const handler={data:pending,nodes:[0,none,none,0,0,0,0,1],handlers:[0,0,0,1],actions:[0,0,0,0,0],args:[6]}
    plan(2,2,handler)
    plan(2,2,{...handler,actions:[0,0,0,0,6],args:[0],roots:2})
    plan(2,-1,{...handler,roots:1})
    plan(2,-3,{...handler,args:[]})
    plan(2,-3,{...handler,handlers:[0,0,2,0]})
    for(const pair of [[0,6,0,0],[0,0,0,6]]){
        const r={data:pending,regions:[0,none,none,0,...pair,0,0],baked:[none]}
        plan(2,2,{...r,roots:2})
        plan(2,-1,{...r,roots:1})
    }
    plan(2,2,{data:pending,derives:[6],roots:1})
    plan(2,-1,{data:pending,derives:[6],roots:0})
    for(const op of [43,45,50,53,56,57,58,59,60,8,42,54,55]){
        plan(2,[8,42,54,55].includes(op)?0:2,{data:op.toString(16).padStart(2,"0")+"0000000028",derives:[6]})
    }
    plan(0,0,{given:[1],data:simple})
    plan(0,1,{given:[6]})
    plan(0,1,{given:[6],resources:[],roots:1,ends:0})
    plan(0,1,{given:[6],roots:1,ends:1})
    plan(0,-3,{given:[6],resources:[...one,7,0,1,0,0,0,0]})
    plan(0,1,{given:[6],data:"2a0100000028"+slot,resources:[...one,7,0,1,0,0,0,0],args:[span(6,6)]})
    plan(0,-3,{given:[7]})
    plan(0,-1,{given:[6],roots:0})
    plan(0,-1,{given:[6],stack:0})
    plan(0,-1,{given:[6],dst:11})
    plan(0,-1,{given:[6],ends:0})
    plan(0,-3,{resources:one.slice(1)})
    plan(4,-3)
    const page={data:"2a0000000028"+slot,given:[6],pages:[9,span(6,6),0]}
    plan(0,1,{...page,ranges:2})
    plan(0,-1,{...page,ranges:1})
    plan(0,0,{...page,pages:[10,span(6,6),0]})
    plan(0,-3,{...page,pages:[9]})
    const loads={data:slot+"060100000028",given:[6],init:[span(6,6),0]}
    const output=plan(3,2,loads)
    assert.deepEqual([output(0),output(1)],[0,1])
    plan(3,1,{...loads,router:1})
}
// Each optional focused probe is part of that file's sweep inputs.
for(const source of readdirSync("oracle/extra").filter(s=>s.endsWith(".mjs")).sort()){
    if(process.env.EXPR_FILE && process.env.EXPR_FILE!==source.replace(".mjs",".lsrk"))continue
    const probe=await import("./extra/"+source)
    probe.check({k,heap,call,empty,invalid,assert,hit:()=>calls++})
}
console.log(JSON.stringify({calls,bytes:binary.length}))
