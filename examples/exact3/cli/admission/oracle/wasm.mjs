import assert from 'node:assert/strict'
import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const [rows,traces]=JSON.parse(fs.readFileSync('formatted.json'))
const base=k.memory.grow(2)*65536, mem=Buffer.from(k.memory.buffer)
const at=i=>base+512+8192*i
let calls=0
function slice(i,n){
    const ref=base+i*8
    mem.writeUInt32LE(at(i),ref)
    mem.writeUInt32LE(n,ref+4)
    return ref
}
function loan(i,s){
    const b=Buffer.from(s)
    assert.ok(b.length<=8192)
    b.copy(mem,at(i))
    return slice(i,b.length)
}
function call(rc) {
    assert.equal(rc,0)
    ++calls
    return Number(mem.readBigInt64LE(base+128))
}
for(const [args,expected] of rows){
    const inputs=args.slice(0,8).map((s,i)=>loan(i,s))
    const words=args[8]
    words.forEach((v,i)=>mem.writeUInt32LE(v,at(8)+4*i))
    const n=expected.length
    for(const cap of new Set([0,1,3,4,n-1,n,n+1])){
        mem.fill(0xcd,at(9),at(9)+cap+1)
        const len=call(k.laser_xcli_fmt(...inputs,slice(8,9),slice(9,cap),base+128))
        assert.equal(mem[at(9)+cap],0xcd)
        if(cap<n)assert.equal(len,-1)
        else{
            assert.equal(len,n)
            assert.deepEqual(mem.subarray(at(9),at(9)+n),Buffer.from(expected))
        }
    }
    assert.equal(call(k.laser_xcli_fmt(...inputs,slice(8,8),slice(9,n),base+128)),-2)
    mem.writeUInt32LE(7,at(8))
    assert.equal(call(k.laser_xcli_fmt(...inputs,slice(8,9),slice(9,n),base+128)),-2)
}
const state=i=>Number(mem.readBigUInt64LE(at(1)+8*i))
function step(len,r,c,cap=128,w=6){
    mem[at(2)+cap]=0xcd
    const op=call(k.laser_xcli_fmt_write(loan(0,"a"),19,BigInt(len),r,BigInt(c),slice(1,w),slice(2,cap),base+128))
    assert.equal(mem[at(2)+cap],0xcd)
    return op
}
for(const [n,steps,replies,counts,sibling,message,status,failure,taken] of traces){
    mem.fill(0,at(1),at(1)+48)
    let r=0,c=0,done=0,attempt=0
    for(const [i,want] of steps.entries()){
        const name='.a.exact-fmt.19.'+attempt
        const size=want===2?name.length:want===0?message.length:0
        if(size){
            const saved=Buffer.from(mem.subarray(at(1),at(1)+48))
            for(const cap of [0,1,size-1]){
                assert.equal(step(n,r,c,cap),-1)
                assert.deepEqual(mem.subarray(at(1),at(1)+48),saved)
            }
        }
        const op=step(n,r,c,size)
        assert.equal(op,want)
        assert.equal(state(2),done)
        if(op===2){
            assert.equal(state(1),attempt++)
            assert.equal(state(4),name.length)
            assert.equal(mem.toString('utf8',at(2),at(2)+size),name)
        }
        if(op===3)assert.equal(state(4),n-done)
        if(op===0){
            assert.deepEqual([0,1,3,4,5].map(state),[9,taken,status,size,failure])
            assert.equal(mem.toString('utf8',at(2),at(2)+size),message)
            assert.equal(step(n,0,0),-2)
        }
        r=replies[i]
        c=counts[i]
        done+=c
    }
}
const set=(i,n)=>mem.writeBigUInt64LE(BigInt(n),at(1)+8*i)
for(const [op,code,count] of [[0,1,0],[0,0,1],[2,0,1],[3,0,6],[3,2,1],[6,3,0],[7,4,0],[9,0,0]]){
    mem.fill(0,at(1),at(1)+48)
    set(0,op)
    assert.equal(step(5,code,count),-2)
}
mem.fill(0,at(1),at(1)+48)
assert.equal(step(5,0,0,128,5),-1)
set(2,6)
assert.equal(step(5,0,0),-2)
set(2,0)
set(1,1000)
assert.equal(step(5,0,0),-2)

function verify(fn,answer){
    const size=answer.length
    for(const cap of new Set([0,Math.max(size-1,0),size,size+1])){
        mem[at(9)+cap]=0xcd
        const n=call(fn(slice(9,cap)))
        assert.equal(n,cap<size?-1:size)
        if(n>0)assert.deepEqual(mem.subarray(at(9),at(9)+size),Buffer.from(answer))
        assert.equal(mem[at(9)+cap],0xcd)
    }
}
const clearRead=()=>mem.fill(0,at(1),at(1)+32)
function read(bytes,limit,reply=0,count=0,cap=128,words=4){
    return call(k.laser_xcli_check_read(loan(0,bytes),BigInt(limit),reply,BigInt(count),
        slice(1,words),slice(2,cap),base+128))
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('editor.json'))){
    switch(kind){
    case 'id':{
        const [id,warn,expected]=v
        assert.equal(k.laser_xcli_check_id(loan(0,id),Number(warn),base+128),0)
        assert.equal(mem.readUInt32LE(base+128),expected)
        calls++
        break
    }
    case 'mode':{
        const [host,target,alias,flags,expected]=v
        const args=[loan(0,host),loan(1,target),loan(2,alias)]
        flags.forEach((b,i)=>mem.writeUInt32LE(b,at(3)+4*i))
        verify(dst=>k.laser_xcli_check(...args,slice(3,6),dst,base+128),expected)
        assert.equal(call(k.laser_xcli_check(...args,slice(3,5),slice(9,0),base+128)),-2)
        break
    }
    case 'path':{
        const [path,reply,expected]=v
        verify(dst=>k.laser_xcli_check_overlay(loan(0,"editor"),loan(1,path),reply,
            slice(3,512),dst,base+128),expected)
        break
    }
    case 'buffers':{
        const [s,expected]=v
        const input=loan(0,s),n=Buffer.byteLength(s)
        verify(dst=>k.laser_xcli_check_buffers(input,slice(3,n),dst,base+128),expected)
        if(n)assert.equal(call(k.laser_xcli_check_buffers(input,slice(3,n-1),slice(9,0),base+128)),-1)
        break
    }
    case 'read':{
        const [s,limit,err]=v
        clearRead()
        let pos=0,n=0
        for(let i=0;i<8;i++){
            const saved=Buffer.from(mem.subarray(at(1),at(1)+32))
            const op=read(s.slice(0,pos),limit,0,n)
            if(op===0){
                assert.equal(state(0),2)
                assert.equal(state(1),pos)
                assert.equal(state(3),err?2:0)
                if(err){
                    assert.equal(mem.toString('utf8',at(2),at(2)+state(2)),err)
                    saved.copy(mem,at(1))
                    assert.equal(read(s.slice(0,pos),limit,0,n,Buffer.byteLength(err)-1),-1)
                    assert.deepEqual(mem.subarray(at(1),at(1)+32),saved)
                }
                break
            }
            assert.equal(op,1)
            assert.equal(state(2),Math.min(65536,Number(limit)-pos+1))
            assert.ok(i<7)
            n=Math.min(1,state(2),s.length-pos)
            pos+=n
        }
        break
    }
    default:assert.fail(kind)
    }
}
for(const limit of [65533,65534,65535,65536,65537,16777216]){
    clearRead()
    assert.equal(read([],limit),1)
    assert.equal(state(2),Math.min(65536,limit+1))
    const before=Buffer.from(mem.subarray(at(1),at(1)+32))
    assert.equal(read([],limit,1),1)
    assert.deepEqual(mem.subarray(at(1),at(1)+32),before)
    assert.equal(read([],limit,2),0)
    assert.equal(state(3),1)
    assert.equal(read([],limit),-2)
}
clearRead()
assert.equal(read([],0,0,0,0),1)
assert.equal(read([],0,0,0,0),0)
assert.equal(state(3),0)
clearRead()
assert.equal(read([],0,0,0,0,3),-1)
assert.equal(read([],0,1),-2)
assert.equal(read([1],0,0,1),-2)
assert.equal(read([],0),1)
assert.equal(read([],0,3),-2)
assert.equal(read([1],0,1,1),-2)
assert.equal(read([1,2],0,0,2),-2)
assert.equal(read([],0,0,1),-2)
assert.equal(read([1],0),-2)
assert.equal(call(k.laser_xcli_check_overlay(loan(0,''),loan(1,'x.contract'),3,slice(3,0),slice(9,0),base+128)),-2)
function admitBool(rc,want){
    assert.equal(rc,0)
    assert.equal(mem.readUInt8(base+128),Number(want))
    calls++
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('admissions.json'))){
    switch(kind){
    case 'missing':{
        const [name,hint,p,count,r,e,g,expected]=v
        const key=loan(1,name)
        admitBool(k.laser_xcli_admit_guidance(key,Number(r),Number(e),base+128),g)
        verify(dst=>k.laser_xcli_admit(loan(0,"ios"),key,loan(2,hint),BigInt(count),
            Number(r),Number(e),Number(p),dst,base+128),expected)
        break
    }
    case 'style':{
        const [name,start,idx]=v
        for(const len of [0,1]){
            mem.writeBigUInt64LE(0n,at(1))
            assert.equal(k.laser_xcli_admit_style(loan(0,name),slice(1,len),base+128),0)
            assert.equal(mem.readUInt32LE(base+128),len?start:0)
            assert.equal(mem.readBigUInt64LE(at(1)),len?BigInt(idx):0n)
            calls++
        }
        break
    }
    case 'duplicate':{
        const [key,old,a,b,n,result]=v
        admitBool(k.laser_xcli_admit_duplicate(loan(0,key),loan(1,old),
            loan(2,a),loan(3,b),n,base+128),result)
        break
    }
    case 'finding':{
        const [files,rows,key,p,expected,ids]=v
        rows.forEach((v,i)=>mem.writeBigUInt64LE(BigInt(v),at(1)+8*i))
        const receive=(dst,n=ids.length,w=rows.length)=>
            k.laser_xcli_admit_finding(loan(0,files),slice(1,w),loan(2,'app.contract'),loan(3,'ios'),
                loan(4,'message'),loan(5,key),Number(p),slice(6,n),dst,base+128)
        verify(dst=>receive(dst),expected)
        ids.forEach((v,i)=>assert.equal(mem.readUInt32LE(at(6)+4*i),v))
        if(ids.length){
            assert.equal(call(receive(slice(9,2048),ids.length-1)),-1)
            assert.equal(call(receive(slice(9,2048),ids.length,rows.length-1)),-2)
            for(const offset of [0,8]){
                mem.writeBigUInt64LE(0xffffffffffffffffn,at(1)+offset)
                assert.equal(call(receive(slice(9,2048))),-2)
                mem.writeBigUInt64LE(BigInt(rows[offset/8]),at(1)+offset)
            }
        }
        break
    }
    default:assert.fail(kind)
    }
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('module.json'))){
    switch(kind){
    case 'arg':{
        const [t,name,receipt,expected]=v
        verify(dst=>k.laser_xcli_module(loan(0,t),loan(1,name),loan(2,''),0,Number(receipt),
            slice(3,512),slice(4,512),dst,base+128),expected)
        break
    }
    case 'files':{
        const [slug,files,created]=v
        verify(dst=>k.laser_xcli_module_files(loan(0,slug),slice(1,128),slice(2,128),dst,base+128),files)
        verify(dst=>k.laser_xcli_module_created(loan(0,slug),loan(1,files),dst,base+128),created)
        assert.equal(call(k.laser_xcli_module_created(loan(0,slug),loan(1,files.slice(0,-1)),slice(9,100),base+128)),-2)
        break
    }
    case 'manifest':{
        const [doc,id,result]=v
        const transform=(dst,words=512)=>k.laser_xcli_module_manifest(loan(0,doc),loan(1,id),
            slice(2,words),slice(3,512),slice(4,512),dst,base+128)
        if(result.length) verify(dst=>transform(dst),result)
        else assert.equal(call(transform(slice(9,512))),0)
        if(doc.length)assert.equal(call(transform(slice(9,512),0)),-1)
        break
    }
    case 'failure':{
        const [inspect,mode,subject,reason,result]=v
        verify(dst=>k.laser_xcli_module_failure(Number(inspect),mode,loan(0,subject),loan(1,reason),slice(2,2048),dst,base+128),result)
        break
    }
    case 'inspect':{
        const [doc,release,rows,host,path,receipt,parent,result]=v
        const form=(dst,row=rows)=>k.laser_xcli_module_inspect(loan(0,doc),loan(1,release),loan(2,row),
            loan(3,host),loan(4,path),Number(receipt),Number(parent),slice(5,512),slice(6,512),slice(7,512),dst,base+128)
        verify(dst=>form(dst),result)
        if(rows.length)assert.equal(call(form(slice(9,4096),rows.slice(0,-1))),-2)
        break
    }
    case 'steps':{
        const [seq,changed,failed,reason,prefix,index,msg]=v
        mem.fill(0,at(1),at(1)+64)
        for(let i=0;i<6;i++)mem.writeBigUInt64LE(BigInt(i+4),at(2)+i*8)
        const advance=(r,n,size=128)=>call(k.laser_xcli_admission_step(loan(0,"a"),loan(3,changed?"b":"a"),
                slice(2,6),r,BigInt(n),slice(1,8),slice(9,size),base+128))
        let r=0,n=0
        for(let i=0;i<seq.length;i+=3){
            if(!seq[i] && msg){
                const before=Buffer.from(mem.subarray(at(1),at(1)+64))
                assert.equal(advance(r,n,msg.length-1),-1)
                assert.deepEqual(mem.subarray(at(1),at(1)+64),before)
            }
            const op=advance(r,n)
            assert.equal(op,seq[i])
            if(op===11||op===15)assert.equal(state(2)+state(3),op===11?4:state(1)+5)
            r=seq[i+1];n=seq[i+2]
        }
        assert.deepEqual([0,1,3,4,5,6,7].map(state),[22,index,msg.length,failed,reason,prefix,0])
        assert.equal(mem.toString('utf8',at(9),at(9)+state(3)),msg)
        assert.equal(advance(0,0),-2)
        break
    }
    case 'receipt':{
        const [seq,written,error]=v
        mem.fill(0,at(1),at(1)+24)
        let r=0,n=0
        for(let i=0;i<seq.length;i+=3){
            assert.equal(call(k.laser_xcli_module_receipt(7n,r,BigInt(n),slice(1,3),base+128)),seq[i])
            r=seq[i+1];n=seq[i+2]
        }
        assert.deepEqual([0,1,2].map(state),[5,written,error])
        assert.equal(call(k.laser_xcli_module_receipt(7n,0,0n,slice(1,3),base+128)),-2)
        break
    }
    default:assert.fail(kind)
    }
}
for(const [op,reply,count] of [[1,0,1],[11,1,1],[15,0,5],[11,3,1]]){
    mem.fill(0,at(1),at(1)+64)
    mem.writeBigUInt64LE(BigInt(op),at(1))
    mem.writeBigUInt64LE(1n,at(1)+16)
    mem.writeBigUInt64LE(4n,at(1)+24)
    const before=Buffer.from(mem.subarray(at(1),at(1)+64))
    assert.equal(call(k.laser_xcli_admission_step(loan(0,'a'),loan(3,'a'),
        slice(2,6),reply,BigInt(count),slice(1,8),slice(9,128),base+128)),-2)
    assert.deepEqual(mem.subarray(at(1),at(1)+64),before)
}
function manifestGuard(doc,id,cap){
    return call(k.laser_xcli_module_manifest(loan(0,doc),loan(1,id),
        slice(2,128),slice(3,128),slice(4,128),slice(9,cap),base+128))
}
assert.equal(manifestGuard('{','local/a',3),-1)
assert.equal(manifestGuard('{','local/a',4),0)
for(const bad of ['local/a-','local/a-1','local/a--b','local/','other/a']){
    assert.equal(manifestGuard('{}',bad,128),-2)
}
assert.equal(manifestGuard('{}','local/a',4),-1)
for(const [kind,...v] of JSON.parse(fs.readFileSync('report.json'))){
    const expected=v.pop()
    switch(kind){
    case 'issue':{
        const args=v.slice(0,6).map((s,i)=>loan(i,s))
        v.slice(6).forEach((n,i)=>mem.writeUInt32LE(n,at(6)+4*i))
        const issue=(dst,n=6)=>k.laser_xcli_check_issue(...args,slice(6,n),dst,base+128)
        verify(dst=>issue(dst),expected)
        assert.equal(call(issue(slice(9,1024),5)),-2)
        if(v[5]){
            mem[at(5)]=0
            assert.equal(call(issue(slice(9,1024))),-2)
            for (const hole of ['{','{}','{ }','{   }','{"":0]', '["":0}']){
                args[5]=loan(5,hole)
                assert.equal(call(issue(slice(9,1024))),-2)
            }
            args[5]=loan(5,'{"":0}')
            assert.ok(call(issue(slice(9,1024)))>0)
        }
        break
    }
    case 'platform':{
        const [host,present,strict,ok]=v
        assert.equal(k.laser_xcli_check_platform(loan(0,host),Number(present),Number(strict),Number(ok),base+128),0)
        assert.equal(mem.readUInt32LE(base+128),expected)
        calls++
        break
    }
    case 'target':{
        const [target,host,file,msg,r,e,line]=v
        verify(dst=>k.laser_xcli_check_target(loan(0,target),loan(1,host),loan(2,file),loan(3,msg),
            Number(r),Number(e),BigInt(line),dst,base+128),expected)
        break
    }
    case 'final':{
        const [target,host,holes,lines,p,ok,f,errors]=v
        const emit=(dst,h,l)=>k.laser_xcli_check_report(loan(0,target),loan(1,host),loan(2,h),loan(3,l),
            Number(p),Number(ok),Number(f),BigInt(errors),dst,base+128)
        verify(dst=>emit(dst,holes,lines),expected)
        if(holes.length)assert.equal(call(emit(slice(9,1024),holes.slice(0,-1),lines)),-2)
        if(lines.length)assert.equal(call(emit(slice(9,1024),holes,lines.slice(0,-1))),-2)
        break
    }
    default:assert.fail(kind)
    }
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('paths.json'))){
    const expected=v.pop()
    switch(kind){
    case 'path':{
        const [cwd,path,relative]=v
        const emit=dst=>k.laser_xcli_admit_display(loan(0,path),loan(1,''),loan(2,cwd),0,dst,base+128)
        if(relative)verify(emit,Buffer.from(expected))
        else assert.equal(call(emit(slice(9,512))),-3)
        break
    }
    case 'reply':{
        const [file,path,cwd,phase]=v
        const emit=dst=>k.laser_xcli_admit_display(loan(0,file),loan(1,path),loan(2,cwd),phase,dst,base+128)
        if(phase===1)assert.equal(call(emit(slice(9,512))),-4)
        else verify(emit,Buffer.from(expected))
        break
    }
    case 'key':{
        const [key,style]=v
        assert.equal(k.laser_xcli_admit_lookup(loan(0,key),Number(style),base+128),0)
        assert.equal(mem.readUInt32LE(base+128),expected)
        calls++
        break
    }
    case 'span':{
        const [src,line,col,last]=v
        verify(dst=>k.laser_xcli_admit_span(loan(0,src),line,col,last,dst,base+128),expected)
        break
    }
    default:assert.fail(kind)
    }
}
assert.equal(call(k.laser_xcli_admit_display(loan(0,''),loan(1,''),loan(2,''),4,slice(9,0),base+128)),-2)
verify(dst=>k.laser_xcli_admit_display(loan(0,''),loan(1,[47,255]),loan(2,'/'),2,dst,base+128),Buffer.from('�'))
mem.fill(0,at(1),at(1)+24)
for(const op of [1,3,0])
    assert.equal(call(k.laser_xcli_module_receipt(0n,0,0n,slice(1,3),base+128)),op)
assert.deepEqual([0,1,2].map(state),[5,0,0])
{
    const count=n=>[n,0,0,0]
    const row=[...count(1),88,...count(0),...count(1),...count(1),65,...count(1),66,...count(0)]
    const manifest='{"link":["local/","local/a"]}'
    const json='{"files":[],"link":["local/","local/a"],"surface":{},"target":"web"}'
    const text='App modules for X on web\n  local/ selected by app.json link\n  local/a selected by app.json link\n  No local packages selected.\n  A opens B\n'
    const bytes=s=>[...count(s.length),...Buffer.from(s)]
    verify(dst=>k.laser_xcli_module_inspect(loan(0,manifest),loan(1,'{}'),loan(2,row),loan(3,'web'),loan(4,''),
        0,0,slice(5,512),slice(6,512),slice(7,512),dst,base+128),[...count(1),...bytes(json),...bytes(text)])
}
verify(dst=>k.laser_xcli_module(loan(0,'inspect'),loan(1,'web'),loan(2,'./p'),1,0,
    slice(3,32),slice(4,32),dst,base+128),[5,0,0,0,3,0,0,0,46,47,112])
assert.equal(call(k.laser_xcli_module_failure(1,3,loan(0,'f'),loan(1,'!'),slice(2,3),slice(9,512),base+128)),-1)
for(const [a,b] of [[0,16],[16,12]]){
    assert.equal(call(k.laser_xcli_module_files(loan(0,'a'),slice(1,a),slice(2,b),slice(9,2048),base+128)),-1)
}
{
    const files=Buffer.alloc(44)
    const publish=()=>call(k.laser_xcli_module_created(loan(0,'a'),loan(1,files),slice(9,512),base+128))
    files[0]=4
    assert.equal(publish(),-2)
    files[0]=5
    assert.ok(publish()>0)
    files.writeUInt32LE(0xffffffff,8)
    assert.equal(publish(),-2)
}
admitBool(k.laser_xcli_admit_duplicate(loan(0,'color'),loan(1,'style.color'),loan(2,'x'),loan(3,'x'),1,base+128),false)
assert.equal(call(k.laser_xcli_check_overlay(loan(0,''),loan(1,'ab'),2,slice(3,1),slice(9,64),base+128)),-1)
import {contextCalls} from "./context_wasm.mjs"
{
    const raw='editor/via.contract', key='/editor/a.contract'
    const store=at(0), out=base+128
    const word=(ref,i=0)=>mem.readUInt32LE(ref+4*i)
    const words=(ref,n)=>Array.from({length:n},(_,i)=>word(ref,i))
    mem.fill(0,store,store+24)
    const get=(path,name)=>call(k.laser_xcli_session_buffer(store,slice(1,4),slice(2,64),
        loan(3,path),loan(4,name),slice(5,128),slice(6,128),out))
    const put=(n,len)=> {
        call(k.laser_cli_overlay_put(store,slice(1,n),slice(2,len),loan(3,raw),loan(4,key),loan(5,''),out))
        return words(out,4)
    }
    assert.equal(get(raw,key),4)
    assert.equal(word(at(6)),2)
    for (const [n,len] of [[0,64],[4,0]]) {
        assert.deepEqual(put(n,len),[2,4,0,raw.length+key.length])
        assert.deepEqual(words(store,6),[0,0,0,0,0,0])
    }
    assert.deepEqual(put(4,64),[0,2,1,64-raw.length-key.length])
    for (const [path,name] of [['editor/a.contract',key],[raw,'elsewhere']]) {
        const message='Duplicate Contract buffer for '+path+'.'
        assert.equal(get(path,name),8+message.length)
        assert.deepEqual(words(at(6),2),[0,message.length])
        assert.equal(mem.toString('utf8',at(6)+8,at(6)+8+message.length),message)
    }
    const req=at(7),reply=at(8)
    mem.fill(0,req,req+40)
    mem.fill(0,reply,reply+56)
    for(const [target,source,op,flags,sequence] of [['ios',1,34,0,1],['ios',0,25,7,2],['android',0,25,3,3]]) {
        const issue=()=>{
            call(k.laser_xcli_session_call(req,3,loan(1,target),source,out))
            return word(out)
        }
        const done=()=>{
            call(k.laser_xcli_session_done(req,reply,out))
            return words(out,4)
        }
        assert.equal(issue(),4)
        assert.equal(issue(),1)
        assert.deepEqual(words(req,6),[0,0,sequence,op,3,flags])
        assert.deepEqual(done(),[6,0xffffffff,0,0])
        mem.writeUInt32LE(sequence,reply+8)
        mem.writeBigInt64LE(4n,reply+16)
        mem.writeUInt32LE(sequence===2?1:0,reply+24)
        assert.deepEqual(done(),[sequence===2?1:0,4,1,0])
        assert.equal(word(req,3),0)
    }
    for(const [phase,status] of [[0,0],[1,1],[2,1],[3,0],[4,0]]) {
        call(k.laser_cli_cx_key_step(0,phase,status,loan(3,'dir/a.contract'),loan(4,'/editor'),slice(5,64),out))
        if(phase<4) assert.equal(word(out,1),phase+1)
        else {
            assert.equal(word(out),0)
            assert.equal(mem.toString('utf8',at(5),at(5)+word(out,2)),key)
        }
    }
}
for (const [current,required,expected] of [
    [0,7n,7],[7,7n,7],[7,8n,14],[7,15n,15],
    [2147483648,2147483649n,4294967295],[4294967295,4294967296n,0]
]) {
    call(k.laser_xcli_admission_capacity(current,required,base+128))
    assert.equal(mem.readUInt32LE(base+128),expected)
}
// Check two explicitly empty sets, all seven tags, repeated sites,
// and a name that crosses the single-byte length boundary.
{
    const s=at(10)
    call(k.laser_xcli_site_new(s))
    assert.deepEqual(mem.subarray(s,s+12),Buffer.alloc(12))
    const names=['','n','nn','λ'.repeat(150),'node.text','x','\0']
    const sets=names.map(()=>new Map())
    const put=(name,tag,a,b,n,r)=>{
        call(k.laser_xcli_site_add(s,slice(1,n),slice(2,r),loan(0,name),tag,a,b,base+128))
        return mem[base+128]
    }
    let count=0,used=0
    for(const name of names){
        const stop=used+4+Buffer.byteLength(name)
        assert.equal(put(name,7,0,0,stop-1,0),0)
        assert.equal(put(name,7,0,0,stop,0),1)
        assert.equal(mem.readUInt32LE(at(1)+used),stop-used-4)
        assert.equal(mem.subarray(at(1)+used+4,at(1)+stop).toString(),name)
        used=stop
    }
    for(let j=0;j<names.length;j++)
        assert.equal(call(k.laser_xcli_site_ids(s,slice(2,0),j+1,slice(3,0),base+128)),0)
    for(let j=0;j<125;j++){
        const group=j%5,tag=(7-j%7)%7
        const a=j%3===0?0xffffffff:3-j%3,b=tag===1||tag===5?j%4:0
        const id=[tag,a,b]
        const rows=sets[group]
        if(!rows.has(String(id))){
            assert.equal(put(names[group],tag,a,b,used,count*4),0)
            count++
        }
        assert.equal(put(names[group],tag,a,b,used,count*4),1)
        rows.set(String(id),id)
        assert.equal(mem.readUInt32LE(s+8),count)
    }
    for(let j=0;j<sets.length;j++){
        const expected=Array.from(sets[j].values()).sort((a,b)=>a[0]-b[0]||a[1]-b[1]||a[2]-b[2]).flat()
        const query=n=>call(k.laser_xcli_site_ids(s,slice(2,count*4),j+1,slice(3,n),base+128))
        if(expected.length)assert.equal(query(expected.length-1),-1)
        assert.equal(query(expected.length),expected.length)
        expected.forEach((word,i)=>assert.equal(mem.readUInt32LE(at(3)+4*i),word))
    }
}
for(const [text,preview,hint] of JSON.parse(fs.readFileSync('guidance.json'))){
    const want=Buffer.from(hint??'')
    const input=loan(0,text)
    for(const cap of new Set([0,Math.max(0,want.length-1),want.length,want.length+1])){
        mem[at(9)+cap]=0xfe
        const n=call(k.laser_xcli_platform_guidance(Number(preview),input,slice(9,cap),base+128))
        assert.equal(n,cap<want.length?-1:want.length)
        if(n>=0)assert.deepEqual(mem.subarray(at(9),at(9)+n),want)
        assert.equal(mem[at(9)+cap],0xfe)
    }
}
for(const preview of [0,1]){
    assert.equal(call(k.laser_xcli_platform_guidance(preview,loan(0,[0xff]),slice(9,256),base+128)),preview?0:-2)
}
console.log(calls+await contextCalls())
