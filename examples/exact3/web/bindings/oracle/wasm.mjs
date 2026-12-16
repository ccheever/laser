import assert from "node:assert/strict"
import {readFileSync} from "node:fs"
const {instance:{exports:abi}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const k={...abi}
if (process.env.WEB_CAPTURE) (await import('./capture.mjs')).capture(k,process.env.WEB_CAPTURE)
const partsOnly=process.env.BINDINGS_FAST==='parts'
const constantsOnly=process.env.BINDINGS_FAST==='constants'
if (process.argv[3]) {
    if (typeof k[process.argv[3]]!=="function") throw Error(process.argv[3])
    k[process.argv[3]]=()=>0
}
const scratch=k.memory.grow(4)*65536
const rows=JSON.parse(readFileSync("oracle/vectors.json"))
let calls=0
for (const [op,flags,source,result,x,y] of constantsOnly||partsOnly?[]:rows) {
    const input=Buffer.from(source)
    const answer=Buffer.from(result.Ok ?? result.Err)
    for (const capacity of answer.length ? [answer.length,answer.length-1] : [0]) {
        const base=scratch
        if (k.memory.buffer.byteLength<base+input.length+capacity+128)
            k.memory.grow(Math.ceil((input.length+capacity+128)/65536))
        const before=Buffer.from(k.memory.buffer)
        const dst=base+64+input.length
        const values=[base+64,input.length,base+32,1,dst,capacity]
        values.forEach((x,i)=>before.writeUInt32LE(x,base+i*4))
        before.fill(0xa5,base+32,dst+capacity+1)
        input.copy(before,base+64)
        let rc
        if (op===12) {
            const args=[x,y].map((s,i)=>{
                const desc=base+48+i*8
                const address=base+65536+i*65536
                const bytes=Buffer.from(s)
                before.writeUInt32LE(address,desc)
                before.writeUInt32LE(bytes.length,desc+4)
                bytes.copy(before,address)
                return desc
            })
            rc=k.laser_web_bindings_dom(base,...args,flags,base+8,base+16,base+40)
        } else if (op===13) {
            rc=k.laser_web_bindings_scope_runtime(base,flags,x,y,base+8,base+16,base+40)
        } else {
            rc=k.laser_web_bindings_emit(op,flags,base,base+8,base+16,base+40)
        }
        assert.equal(rc,0)
        const after=Buffer.from(k.memory.buffer)
        const length=Number(after.readBigInt64LE(base+40))
        assert.equal(after[dst+capacity],0xa5)
        if (capacity<answer.length) assert.equal(length,-1)
        else {
            assert.equal(length,answer.length)
            assert.deepEqual(after.subarray(dst,dst+length),answer)
            assert.equal(after.readUInt32LE(base+32),result.Err===undefined ? 0 : 5)
        }
        calls++
    }
}


function query(name,args,expected,type="bool") {
    const ram=Buffer.from(k.memory.buffer)
    let desc=scratch, start=scratch+128
    const params=args.map(a=>{
        if (typeof a==="number"||typeof a==="bigint") return a
        const d=desc
        desc+=8
        ram.writeUInt32LE(start,d)
        ram.writeUInt32LE(a.length,d+4)
        const buf=Buffer.from(a.buffer)
        buf.copy(ram,start)
        start+=(buf.length+7)&~7
        return d
    })
    const out=scratch+120
    ram.fill(255,out,out+8)
    assert.equal(k['laser_web_'+name](...params,out),0,name)
    const value=type==="bool"?ram[out]:type==="i64"?Number(ram.readBigInt64LE(out)):type==="u64"?Number(ram.readBigUInt64LE(out)):ram.readUInt32LE(out)
    assert.equal(value,expected,name)
    calls++
}
const bytes=a=>new Uint8Array(a)
const words=a=>new Uint32Array(a.flat())
for (const [op,arg,a,b,value,direct,key] of JSON.parse(readFileSync("oracle/queries.json")).concat(JSON.parse(readFileSync("oracle/target-pairs.json")),JSON.parse(readFileSync("oracle/style-cases.json")))) {
    if (constantsOnly && op!==11) continue
    if (partsOnly && ![27,31].includes(op)) continue
    if (op===31) {
        const [prior,text,old]=a, [src,name]=b, [css,paint,tokens]=value
        const read=i=>Buffer.from(k.memory.buffer).readUInt32LE(scratch+8*i)
        const inputs=[...arg,bytes(prior),bytes(text),words(old)]
        const publish=(args,n,m,want)=>query('bindings_style_publish',[...args,words(Array(n).fill(0)),bytes(m)],want,'i64')
        publish(inputs,paint.length,css.length,paint.length/2*2**32+css.length)
        assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,read(3),paint.length)),paint)
        assert.deepEqual(Array.from(new Uint8Array(k.memory.buffer,read(4),css.length)),css)
        publish(inputs,paint.length,css.length-1,-1)
        if(paint.length) publish(inputs,paint.length-1,css.length,-1)
        for(const [index,v] of [[0,3],[0,0],[3,bytes([...prior,255])],[5,words([1])]]) {
            const invalid=inputs.slice()
            invalid[index]=v
            publish(invalid,paint.length,css.length,-2)
        }
        if((arg[0]&3)===2) publish([arg[0],65536,...inputs.slice(2)],paint.length,css.length,-2)
        const put=(before,size,want)=>query('bindings_style_token',[bytes(before),bytes(name),bytes(text),bytes(size)],want,'i64')
        put(src,tokens.length,tokens.length)
        assert.deepEqual(Array.from(new Uint8Array(k.memory.buffer,read(3),tokens.length)),tokens)
        put(src,tokens.length-1,-1)
        put([...src,255],tokens.length,-2)
    }
    if (op===29 || op===30) {
        const wide=b.map(row=>new BigUint64Array(row.map(BigInt)))
        const slots=new Uint32Array(256)
        slots.set(key)
        const src=op===29 ? [...arg,bytes(a),bytes(key),...wide,words(direct)] :
            [arg,key.length,bytes(a),...wide.slice(0,6),words(direct),wide[6],slots]
        const name=op===29?'bindings_member_policy':'bindings_reached'
        const dst=new BigUint64Array(256)
        const args=[...src,new BigUint64Array(256),new Uint32Array(64),new BigUint64Array(256),dst]
        query(name,args,op===29?value:value.length,'i64')
        if(op===30) {
            const start=Buffer.from(k.memory.buffer).readUInt32LE(scratch+13*8)
            assert.deepEqual(Array.from(new BigUint64Array(k.memory.buffer,start,value.length),Number),value)
            for(const idx of [10,11,12,13]) {
                const short=args.slice()
                short[2+idx]=new BigUint64Array(0)
                if (idx===11 && !direct.length) continue
                if (idx===13 && !value.length) continue
                query(name,short,-1,'i64')
            }
        }
    }
    if (op===28) {
        const raw=bytes(Buffer.from(a)), args=[raw,bytes(Buffer.from(b)),...arg]
        if(raw.length) query('bindings_symbol',[...args,bytes(raw.length-1),new Uint32Array(3)],-1,'i64')
        query('bindings_symbol',[...args,bytes(raw.length),new Uint32Array(2)],-1,'i64')
        query('bindings_symbol',[...args,bytes(raw.length),new Uint32Array(3)],value,'i64')
        if(value>=0) {
            const ram=Buffer.from(k.memory.buffer), out=ram.readUInt32LE(scratch+24)
            const start=ram.readUInt32LE(scratch+16)+ram.readUInt32LE(out)
            assert.deepEqual([ram.readUInt32LE(out+4),ram.readUInt32LE(out+8)],key)
            assert.deepEqual(ram.subarray(start,start+value),Buffer.from(direct))
        }
    }
    if (op===0) query('bindings_style',[arg,1,1],value,'u32')
    if (op===1) query('bindings_pure',[arg],value)
    if (op===2) {
        query('bindings_scalar_leaf',[bytes(a),bytes(b)],value)
        query('bindings_direct_read',[bytes(a)],direct,'u64')
    }
    if (op===3) query('binding_members_read',[bytes(a),bytes(b)],value)
    if (op===4) query('bindings_fixed_slot',[a,arg,...b.map(words)],value)
    if (op===18) query('bindings_selection',[arg,...a.map(words)],value,'u32')
    if (op===19) query('bindings_dead_arm',[arg,...a,b],value)
    if (op===16) query('bindings_style_action',[arg,a],value,'u32')
    if (op===17) query('bindings_css',[bytes(Buffer.from(a))],value,'u32')
    if (op===13) query('bindings_passive',[arg,...a.map(bytes),...b.map(words)],value)
    if (op===14) {
        const fields=[arg,bytes(Buffer.from(a)),bytes(Buffer.from(b))]
        query('bindings_row_action',[0,...fields],value,'u32')
        if(value) query('bindings_row_action',[1,...fields],direct,'u32')
    }
    if (op===15) {
        const src=[new BigUint64Array(a.map(BigInt)),...b.map(s=>bytes(Buffer.from(s)))]
        const offset=src.reduce((n,row)=>n+((row.byteLength+7)&~7),scratch+128)
        const answer=Buffer.from(value)
        for (const size of [answer.length-1,answer.length]) {
            query('bindings_row',[BigInt(arg),+direct,...src,bytes(size)],size<answer.length?-1:size,'i64')
            if (size===answer.length) assert.deepEqual(Buffer.from(k.memory.buffer).subarray(offset,offset+size),answer)
        }
    }
    if (op===12) {
        query('bindings_visit_answer',[bytes(a),bytes(b),words(direct),arg,bytes(Buffer.from(key)),
            new BigUint64Array(512),new Uint32Array(512),bytes(512),bytes(512),new Uint32Array(512),bytes(512),bytes(512)],value,'u32')
    }
    if (op===27) {
        const args=a.map(x=>bytes(Buffer.from(x)))
        const off=args.reduce((at,v)=>at+((v.byteLength+7)&~7),scratch+128)
        const expected=Buffer.from(value)
        if (expected.length) query('bindings_style_text',[arg,...args,bytes(expected.length-1)],-1,'i64')
        query('bindings_style_text',[arg,...args,bytes(expected.length)],expected.length,'i64')
        assert.deepEqual(Buffer.from(k.memory.buffer,off,expected.length),expected)
        const mask=new BigUint64Array([5n,4n])
        query('bindings_style_parts',[b,64,args[0],mask],direct,'u32')
        const read=()=>Array.from(new BigUint64Array(k.memory.buffer,Buffer.from(k.memory.buffer).readUInt32LE(scratch+8),2))
        assert.deepEqual(read(),[5n,BigInt(4+(b&1))])
        query('bindings_style_parts',[64,63,args[0],mask],4,'u32')
        assert.deepEqual(read(),[5n|(1n<<63n),4n])
        query('bindings_style_parts',[65,128,args[0],mask],0,'u32')
    }
    if (op===26) {
        const args=[bytes(a),words(b),words(direct)]
        const off=args.reduce((at,v)=>at+((v.byteLength+7)&~7),scratch+128)
        if (value.length)query('bindings_arms',[...args,new Uint32Array(value.length-1)],-1,'i64')
        query('bindings_arms',[...args,new Uint32Array(value.length)],value.length,'i64')
        assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,off,value.length)),value)
    }
    if (op===25) {
        const args=a.map(x=>bytes(Buffer.from(x)))
        const off=args.reduce((at,v)=>at+((v.byteLength+7)&~7),scratch+128)
        const expected=Buffer.from(value)
        for(const size of [expected.length-1,expected.length]) {
            query('bindings_member_region',[arg,b,direct,...args,bytes(size)],size<expected.length?-1:size,'i64')
            if(size===expected.length)assert.deepEqual(Buffer.from(k.memory.buffer,off,size),expected)
        }
    }
    if (op===23) {
        const args=[bytes(a),bytes(b),...direct.map(words)]
        const off=args.reduce((at,v)=>at+((v.byteLength+7)&~7),scratch+128)
        if(value.length)query('bindings_writers',[...args,new BigUint64Array(value.length-1)],-1,'i64')
        query('bindings_writers',[...args,new BigUint64Array(value.length)],value.length,'i64')
        assert.deepEqual(Array.from(new BigUint64Array(k.memory.buffer,off,value.length)),value.map(BigInt))
    }
    if (op===24) {
        const args=[bytes(a),arg,bytes(0),words(b),new BigUint64Array(direct.map(BigInt))]
        const off=args.reduce((at,v)=>typeof v==='number'?at:at+((v.byteLength+7)&~7),scratch+128)
        if(value>0) query('bindings_stop_lookup',[...args,new BigUint64Array(value-1)],-9>>>0,'u32')
        query('bindings_stop_lookup',[...args,new BigUint64Array(16)],value>>>0,'u32')
        assert.deepEqual(Array.from(new BigUint64Array(k.memory.buffer,off,key.length)),key.map(BigInt))
    }
    if (op===22) {
        const [count,fields]=direct
        const args=[bytes(Buffer.from(key)),bytes(a),words(b),new BigUint64Array(fields[2]?[17n]:[])]
        const offset=args.reduce((at,v)=>at+((v.byteLength+7)&~7),scratch+128)
        for (const size of [value.length-1,value.length]) {
            query('bindings_plan_row',[fields[0],arg,count,...args,new Uint32Array(5),bytes(size)],size<value.length?-1:size,'i64')
            if (size!==value.length) {
                assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,offset,5)),[0,0,0,0,0])
            } else {
                assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,offset,5)),fields)
                assert.deepEqual(Array.from(new Uint8Array(k.memory.buffer,offset+24,size)),value)
            }
        }
    }
    if (op===21) {
        const args=[bytes(Buffer.from(arg)),bytes(a),words(b),words(direct)]
        const offset=args.reduce((at,v)=>at+((v.byteLength+7)&~7),scratch+128)
        for(const size of value.length?[value.length-1,value.length]:[0]){
            const marks=new Uint32Array(key.length)
            query('bindings_exclusions',[...args,marks,bytes(size)],size<value.length?-1:value.length,'i64')
            if(size===value.length){
                assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,offset,key.length)),key)
                assert.deepEqual(Array.from(new Uint8Array(k.memory.buffer,offset+((marks.byteLength+7)&~7),size)),value)
            }
        }
    }
    if (op===20) {
        const capacity=b.length+arg
        const offset=scratch+128+((a.length+7)&~7)+((b.length*4+7)&~7)
        for (const size of capacity?[capacity-1,capacity]:[0]) {
            const out=new Uint32Array(size).fill(0xdeadbeef)
            query('bindings_versions',[bytes(a),words(b),arg,out],size<capacity?-1:value.length,'i64')
            const expected=size<capacity?Array.from(out):value
            assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,offset,expected.length)),expected)
        }
    }
    if (op===11) {
        const n=arg?16384:1024
        const src=[bytes(a),bytes(b),words(direct),new Uint32Array(512),new BigUint64Array(arg||512),
            new Uint32Array(n),bytes(n),bytes(n),new Uint32Array(n),bytes(n),bytes(n)]
        if (arg) for (const loan of new Set([arg-1,256])) {
            const trial=src.slice()
            trial[4]=new BigUint64Array(loan)
            query('bindings_constant',[key??1,...trial,bytes(value.length)],loan<arg?-1:value.length,'i64')
        }
        const offset=src.reduce((n,row)=>n+((row.byteLength+7)&~7),scratch+128)
        for (const size of value.length?[value.length-1,value.length]:[0]) {
            query('bindings_constant',[key??1,...src,bytes(size)],size<value.length?-1:size,'i64')
            if (size===value.length) assert.deepEqual(Buffer.from(k.memory.buffer).subarray(offset,offset+size),Buffer.from(value))
        }
    }
    if (op===10) {
        const [slot,bits,css,ends]=b
        a.forEach((idx,i)=>query('bindings_stop_request',[arg,i],idx,'u32'))
        if (value.Ok!==undefined) {
            query('bindings_stop_request',[arg,arg],0xffffffff,'u32')
            const expected=Buffer.from(value.Ok)
            const src=[bytes(Buffer.from(slot)),new BigUint64Array(bits.map(BigInt)),bytes(Buffer.from(css)),words(ends)]
            const offset=src.reduce((n,row)=>n+((row.byteLength+7)&~7),scratch+128)
            for (const size of [expected.length,expected.length-1]) {
                const out=new Uint8Array(size).fill(0xa5)
                query('bindings_print',[...src,out],size<expected.length?-1:size,'i64')
                const after=Buffer.from(k.memory.buffer)
                assert.deepEqual(after.subarray(offset,offset+size),size<expected.length?Buffer.from(out):expected)
            }
        } else assert.equal(a.length,ends.length+1)
    }
    if (op===9) {
        const offset=a.reduce((n,row)=>n+((row.length+1)&~1)*4,scratch+128)
        for (const size of value?[value-1,value]:[0]) {
            query('bindings_changing_slots',[arg,...a.map(words),words(Array(size).fill(666))],size<value?-1:value,'i64')
            const after=Buffer.from(k.memory.buffer)
            for (let i=0;i<size;i++) assert.equal(after.readUInt32LE(offset+4*i),size<value?666:b[i])
        }
    }
    if (op===8) {
        const ram=Buffer.from(k.memory.buffer)
        query('bindings_stop_filter',[-arg,+a],value?(-arg>>>0):0,'u32')
        const output=scratch+128
        ram.writeUInt32LE(output,scratch)
        ram.writeUInt32LE(value,scratch+4)
        assert.equal(k.laser_web_bindings_stop_message(arg,+a,scratch,scratch+16),0)
        assert.equal(Number(ram.readBigInt64LE(scratch+16)),value)
        assert.equal(ram.subarray(output,output+value).toString(),b)
        calls++
    }
    if (op===7) {
        query('bindings_name_guard',[bytes(a),words([2,1]),arg],value,'i64')
        query('bindings_visit_name',[bytes(a),words([2,1]),words(b),arg],direct,'u64')
    }
    if (op===6) {
        const count=(a.length-1)/3
        const verdict=value?-value:b.length
        const first=arg||!count?verdict:-10
        for (const [len,expected] of [[0,first],[1,first===-10?(value===6?-6:-11):first],[a.length,verdict]]) {
            query('bindings_stop_next',[arg,count,new BigUint64Array(a.slice(0,len).map(BigInt)),new BigUint64Array(16)],expected>>>0,'u32')
        }
        const ram=Buffer.from(k.memory.buffer)
        const values=a.map(BigInt)
        const input=scratch+128
        const output=scratch+4096
        values.forEach((x,i)=>ram.writeBigUInt64LE(x,input+i*8))
        for (const capacity of b.length?[b.length,b.length-1]:[16]) {
            ;[input,values.length,output,capacity].forEach((x,i)=>ram.writeUInt32LE(x,scratch+i*4))
            ram.fill(0xa5,output,output+136)
            assert.equal(k.laser_web_binding_stops_read(arg,scratch,scratch+8,scratch+16),0)
            const n=ram.readInt32LE(scratch+16)
            assert.equal(n,capacity<b.length?-9:value?-value:b.length)
            if (n>0) b.forEach((x,i)=>assert.equal(ram.readBigUInt64LE(output+i*8),BigInt(x)))
            assert.equal(ram[output+Math.max(n,0)*8],0xa5)
            calls++
        }
    }
    if (op===5) query('bindings_reachable_length',[words(a),words(b)],value)
}
if (partsOnly) {
    assert.ok(calls>0)
    query("bindings_parts_limits",[],1)
    console.log(calls)
    process.exit(0)
}
if (constantsOnly) {
    assert.ok(calls>0)
    query("bindings_constant_limits",[],1)
    query("bindings_constant_scratch",[],1)
    console.log(calls)
    process.exit(0)
}
if (k.laser_web_bindings_private) query('bindings_private',[],1)
if (k.laser_web_bindings_invalid_queries) query("bindings_invalid_queries",[],1)
if (k.laser_web_bindings_private_stops) query("bindings_private_stops",[],1)
if (k.laser_web_bindings_private_slots) query("bindings_private_slots",[],1)
if (k.laser_web_bindings_invalid_print) query("bindings_invalid_print",[],1)
if (k.laser_web_bindings_private_runtime) query("bindings_private_runtime",[],1)
if (k.laser_web_bindings_compiler_cases) query("bindings_compiler_cases",[],1)
if (k.laser_web_bindings_private_constants) query("bindings_private_constants",[],1)
if (k.laser_web_bindings_private_rows) query("bindings_private_rows",[],1)
if (process.env.BINDINGS_LIMITS || k.laser_web_bindings_selection_limits) query("bindings_selection_limits",[],1)
if (process.env.BINDINGS_LIMITS || k.laser_web_bindings_visit_limits) query("bindings_visit_limits",[],1)
if (process.env.BINDINGS_LIMITS || k.laser_web_bindings_style_limits) query("bindings_style_limits",[],1)
if (process.env.BINDINGS_LIMITS || k.laser_web_bindings_constant_limits) query("bindings_constant_limits",[],1)
if (k.laser_web_bindings_plan_limits) query("bindings_plan_limits",[],1)
if (k.laser_web_bindings_version_limits) query("bindings_version_limits",[],1)
if (k.laser_web_bindings_parts_limits) query("bindings_parts_limits",[],1)
if (k.laser_web_bindings_member_limits) query("bindings_member_limits",[],1)
if (k.laser_web_bindings_writer_limits) query("bindings_writer_limits",[],1)
if (k.laser_web_bindings_exclusion_limits) query("bindings_exclusion_limits",[],1)
if (k.laser_web_bindings_constant_scratch) query("bindings_constant_scratch",[],1)
if (k.laser_web_bindings_append_failures) query("bindings_append_failures",[],1)
if (k.laser_web_bindings_symbol_limits) query("bindings_symbol_limits",[],1)
if (k.laser_web_bindings_walk_limits) query("bindings_walk_limits",[],1)
if (k.laser_web_bindings_observe_limits) query("bindings_observe_limits",[],1)
console.log(calls)
