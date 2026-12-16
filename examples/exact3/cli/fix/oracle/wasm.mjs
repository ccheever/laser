import {checkNormalize} from './normalize.mjs'
import {checkController} from './controller.mjs'
import {checkProjection} from './projection.mjs'
import {checkWritten} from './written.mjs'
import {checkReason} from './reason.mjs'
import {checkOutcome} from './outcome.mjs'
import {checkItem} from './item.mjs'
import {checkAsked} from './asked.mjs'
import {checkNames} from './file_name.mjs'
import assert from 'node:assert/strict'
import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const raw=fs.readFileSync(new URL('rows.bin',import.meta.url))
const base=k.memory.grow(9)*65536
const memory=Buffer.from(k.memory.buffer)
const address=i=>base+1024+65536*i
function slice(i,len) {
    const ptr=base+i*8
    memory.writeUInt32LE(address(i),ptr)
    memory.writeUInt32LE(len,ptr+4)
    return ptr
}
let calls=0,pos=0
const get=()=>{const n=raw.readUInt32LE(pos);pos+=4;return n}
const take=()=>{const n=get();const s=raw.subarray(pos,pos+n);pos+=n;return s}
function probe(size,i,query,cap,expected){
    memory.fill(0xcd,address(2),address(2)+cap+1)
    const rc=k.laser_xcli_fix_probe(slice(0,size),i,query,slice(2,cap),base+40)
    assert.equal(rc,0)
    const n=Number(memory.readBigInt64LE(base+40))
    assert.equal(memory[address(2)+cap],0xcd)
    assert.equal(n,typeof expected==='number'?expected:expected.length)
    if(n>0&&query!==3)assert.deepEqual(memory.subarray(address(2),address(2)+n),expected)
    calls++
}
memory.fill(0,address(0),address(0)+8)
probe(8,0,0,0,0)
while(pos<raw.length){
    const dry=get(), data=take(), want=take()
    const count=data.readUInt32LE(data.readUInt32LE(0))
    const slots=5+4*count
    data.copy(memory,address(0))
    function check(query,cap,w,expected) {
        memory.fill(0xcd,address(1),address(1)+512)
        memory.fill(0xcd,address(2),address(2)+want.length+1)
        const rc=k.laser_xcli_fix_rows(slice(0,data.length),dry,query,slice(1,w),slice(2,cap),base+40)
        assert.equal(rc,0)
        const n=Number(memory.readBigInt64LE(base+40))
        assert.equal(memory[address(2)+cap],0xcd)
        assert.equal(memory[address(1)+4*w],0xcd)
        calls++
        if(typeof expected==='number'){assert.equal(n,expected);return}
        assert.equal(n,expected.length)
        assert.deepEqual(memory.subarray(address(2),address(2)+n),expected)
    }
    if(count){
        const head=data.readUInt32LE(data.readUInt32LE(0)+4)
        memory.writeUInt32LE(4,address(0)+head+8)
        check(1,want.length,slots,-1)
        data.copy(memory,address(0))
    }
    check(0,want.length,slots-1,-1)
    check(0,want.length,slots,want)
    check(8,want.length,slots,-2)
    const a=20+4*(want.readUInt32LE(16)+count)
    const b=a+4+want.readUInt32LE(a),c=b+4+want.readUInt32LE(b)
    let end=c+4
    for(let i=0;i<want.readUInt32LE(c);i++){
        for(let j=0;j<2;j++)end+=4+want.readUInt32LE(end)
        end+=8
    }
    const parts=[want,want.subarray(0,a),want.subarray(a,b),want.subarray(b,c),want.subarray(c,end)]
    for(let j=0;j<3;j++){
        const size=4+want.readUInt32LE(end)
        parts.push(want.subarray(end,end+size))
        end+=size
    }
    assert.equal(end,want.length)
    const json=JSON.parse(parts[2].subarray(4))
    for(const [i,item] of json.items.entries()){
        if(item.reason?.id==='fix.edit-invalid'){
            const row=data.readUInt32LE(data.readUInt32LE(0)+4+i*4)
            const title=data.readUInt32LE(row+36)
            probe(data.length,i,3,0,2)
            for(const field of [row+28,row+32,title+4]){
                memory[address(0)+field]^=1
                probe(data.length,i,3,0,0)
                data.copy(memory,address(0))
            }
        }
        for(const [query,value] of [[1,item.reason],[2,item.file]]){
            const bytes=Buffer.from(JSON.stringify(value))
            probe(data.length,i,query,bytes.length,bytes)
            probe(data.length,i,query,bytes.length-1,-1)
        }
    }
    const last=parts[2].lastIndexOf(Buffer.from('"file":'))
    if(last>=0)check(2,last+8,slots,-1)
    for(const [q,part] of parts.entries()){
        for(const n of [0,part.length-1]) check(q,n,slots,-1)
        check(q,part.length,slots,part)
    }
}
assert.equal(pos,raw.length)

for(const [tag,word] of ['applied','would-apply','skipped','failed',null].entries()){
    const size=word?.length??0
    for(const len of new Set([size,Math.max(0,size-1),16])){
        memory.fill(0xcd,address(2),address(2)+18)
        const rc=k.laser_xcli_fix_class(tag,slice(2,len),base+40)
        assert.equal(rc,0)
        const want=tag===4?-2:len<size?-1:((tag>=2?4294967296:0)+size)
        assert.equal(Number(memory.readBigInt64LE(base+40)),want)
        if(want>0)assert.equal(memory.subarray(address(2),address(2)+size).toString(),word)
        assert.equal(memory[address(2)+len],0xcd)
        calls++
    }
}

// Keep immutable inputs disjoint from six owner words and the scratch
// name or digest. Check each request before simulating its completion.
function replace(row,point=0,unix=true) {
    const [name,mode,taken,finish,before,now,bytes,status,detail,sibling,after,kept]=row
    const loan=(i,value)=>{
        const b=Buffer.from(value)
        b.copy(memory,address(i))
        return slice(i,b.length)
    }
    memory.fill(0,address(3),address(3)+48)
    memory.fill(0xcd,address(3)+48,address(3)+56)
    const fields=[loan(0,name),loan(1,before),loan(2,now),17,mode,Number(unix),BigInt(bytes.length)]
    const word=i=>Number(memory.readBigUInt64LE(address(3)+8*i))
    const output=n=>memory.subarray(address(4),address(4)+n)
    function step(reply,count,capacity=192,words=6) {
        memory[address(4)+capacity]=0xcd
        const rc=k.laser_xcli_fix_replace(...fields,reply,BigInt(count),slice(3,words),slice(4,capacity),base+80)
        assert.equal(rc,0)
        calls++
        assert.equal(memory[address(4)+capacity],0xcd)
        assert.equal(memory[address(3)+48],0xcd)
        return Number(memory.readBigInt64LE(base+80))
    }
    assert.equal(step(0,0,192,5),-1)
    assert.equal(step(1,0),-2)
    assert.equal(step(0,1),-2)
    assert.equal(step(4,0),-2)
    assert.equal(step(0,0,0),-1)
    assert.equal(step(0,0,1),-1)
    const expected=i=>'.'+Buffer.from(name).toString()+'.exact-fix.17.'+i
    assert.equal(step(0,0,Buffer.byteLength(expected(0))-1),-1)
    let op=step(0,0,Buffer.byteLength(expected(0)))
    for(let i=0;i<taken;i++){
        assert.equal(op,1)
        assert.equal(output(word(4)).toString(),expected(i))
        if(i===999){
            assert.equal(step(1,0,detail.length-1),-1)
            assert.equal(word(1),999)
            op=step(1,0,detail.length)
        }else op=step(1,0)
    }
    assert.equal(word(1),taken)
    if(taken===1000){
        assert.equal(op,0)
        assert.equal(word(3),status)
        assert.equal(output(word(4)).toString(),detail)
        return
    }
    assert.equal(op,1)
    const actual=output(word(4)).toString()
    assert.equal(actual,expected(taken))
    if(sibling)assert.equal(actual,sibling)
    const requests=[1,2,...(unix?[3]:[]),4,5,...(bytes.length?[6]:[]),7,8,9,10]
    for(const request of requests){
        assert.equal(op,request)
        if(op===point && op!==3){
            op=step(3,0)
            if(point>=6&&point<=8){assert.equal(op,9);op=step(0,0)}
            if(point>1){assert.equal(op,12);op=step(3,0)}
            assert.equal(op,0)
            assert.equal(word(3),1)
            assert.equal(word(5),point)
            return
        }
        if(op===4)assert.equal(word(4),unix?mode|128:0)
        if(op===7)assert.equal(word(4),mode)
        if(op===6){
            assert.equal(word(4),bytes.length)
            assert.equal(step(0,bytes.length+1),-2)
            if(point===13){
                assert.equal(step(0,0),9)
                assert.equal(step(0,0),12)
                assert.equal(step(3,0),0)
                assert.equal(word(3),4)
                return
            }
            assert.equal(step(2,0),6)
            if(bytes.length>1){
                assert.equal(step(0,1),6)
                assert.equal(word(2),1)
                assert.equal(word(4),bytes.length-1)
            }
            op=step(0,word(4))
        }else{
            if(op===10)assert.equal(step(0,0,70),-1)
            op=step(op===point?3:0,0)
        }
    }
    if(status===2){
        assert.equal(op,12)
        assert.equal(word(4),71)
        assert.equal(output(word(4)).toString(),detail)
    }else{
        assert.equal(op,11)
        op=step(finish===2?3:0,0)
    }
    if(status!==0){assert.equal(op,12);op=step(3,0)}
    assert.equal(op,0)
    assert.equal(word(0),13)
    assert.equal(word(4),0)
    assert.equal(word(3),status)
    assert.equal(word(2),bytes.length)
    assert.equal(step(0,0),-2)
    assert.deepEqual(after,status===0&&finish===0?bytes:now)
    assert.equal(kept,mode)
}
const rows=JSON.parse(fs.readFileSync(new URL('files.json',import.meta.url)))
for(const row of rows)replace(row)
for(const point of [1,2,3,4,5,6,7,8,10,13])replace(rows[0],point)
replace(rows[0],0,false)
const invalid=rows[0].slice()
invalid[0]=[102,240,159,128,90]
invalid[9]='.f\uFFFDZ.exact-fix.17.1'
replace(invalid)

// Replay real file outcomes and inject completion failures at each
// operation. Check the effect state before retrying any short loan.
const decisions=JSON.parse(fs.readFileSync(new URL('decisions.json',import.meta.url)))
function decision([g,b,dry,kind,links,error,tag,reason,value,count,after],extra={}){
    const word=i=>Number(memory.readBigUInt64LE(address(3)+8*i))
    const plan=address(6),dst=address(7),state=address(3)
    const unix=extra.unix??true
    Buffer.from(g).copy(memory,address(0))
    Buffer.from(b).copy(memory,address(1))
    memory.fill(0,state,state+48)
    const step=(err=0,{description='',n=g.length,s=6,t=1024,p=1024,q=1024,d=1024}={})=>{
        const text=Buffer.from(description)
        text.copy(memory,address(2))
        memory.fill(0xcd,dst,dst+d+1)
        const rc=k.laser_xcli_fix_file(slice(0,n),slice(1,b.length),slice(2,text.length),
            Number(dry),Number(unix),kind,BigInt(links),err,slice(3,s),slice(4,t),
            slice(5,p),slice(6,q),slice(7,d),base+80)
        assert.equal(rc,0)
        assert.equal(memory[dst+d],0xcd)
        calls++
        return Number(memory.readBigInt64LE(base+80))
    }
    function done(err,description,expected,code,detail){
        const len=Buffer.byteLength(detail),prior=word(0)
        if(len){
            assert.equal(step(err,{description,d:len-1}),-1)
            assert.equal(word(0),prior)
        }
        assert.equal(step(err,{description,d:len}),0)
        assert.equal(word(0),5)
        assert.equal(word(1),len)
        assert.equal(word(2),expected)
        assert.equal(word(3),code)
        assert.equal(memory.subarray(dst,dst+len).toString(),detail)
        assert.equal(step(),-2)
    }
    assert.equal(step(0,{s:5}),-1)
    assert.equal(step(1),-2)
    assert.equal(step(),1)
    assert.equal(step(3),-2)
    assert.equal(step(4),-2)
    if(extra.point===1)return done(2,'permission denied',2,1,'permission denied')
    if(kind||error||(unix&&links>1))return done(error,'',tag,reason,value)
    assert.equal(step(),2)
    if(extra.point===2)return done(1,'',3,1,'there is no file at this path')
    assert.equal(step(0,{t:0}),-1)
    for(const n of [0,3,g.length-1]){
        assert.equal(step(0,{n}),-2)
        assert.equal(word(0),2)
    }
    if(g.length>4)assert.equal(step(0,{p:0}),-1)
    if(g===decisions[6][0]){
        // The first pair of offsets starts at 83. Neither half can
        // be read when fewer than 16 bytes remain.
        for(let n=83;n<99;n++)assert.equal(step(0,{n}),-2)
        // The revision and two keys take 91 bytes. The text will not
        // fit. Do not append a replacement node with a missing value.
        const next=address(4)+64*8
        memory.writeBigUInt64LE(77n,next)
        assert.equal(step(0,{p:91}),-1)
        assert.equal(memory.readBigUInt64LE(next),77n)
        assert.equal(word(0),2)
    }
    assert.equal(step(0,{q:0}),-1)
    if(tag===2)return done(0,'',tag,reason,value)
    assert.equal(step(0,{q:158+count}),-1)
    assert.equal(step(0,{q:159+count}),dry?4:3)
    assert.equal(word(4),159+count)
    assert.equal(word(5),count)
    assert.equal(memory[plan],80)
    assert.equal(memory.readUInt32LE(plan+155),count)
    if(!dry)assert.deepEqual([...memory.subarray(plan+159,plan+159+count)],after)
    if(extra.point===3)return done(3,'changed',2,2,'changed')
    if(extra.point===4)return done(2,'device full',3,1,'device full')
    assert.equal(step(0,{q:158+count}),-2)
    done(0,'',tag,reason,value)
}
for(const row of decisions)decision(row)
for(const point of [1,2,3,4])decision(decisions[6],{point})
for(const kind of [5,6,7]){
    const row=decisions[0].slice()
    row[3]=kind
    row[8]=kind===7?'it is not a regular file':'it is a device'
    decision(row)
}
const multiple=decisions[6].slice()
multiple[4]=2
decision(multiple,{unix:false})
multiple[4]=0xffffffffffffffffn
multiple[6]=2
multiple[7]=1
multiple[8]='it has 18446744073709551615 hard links, and replacing it would part them'
decision(multiple)
for(const missing of [0,1]){
    const supplied='connection refused'
    const expected=missing?'there is no file at this path':supplied
    memory.write(supplied,address(0))
    for(const cap of [0,expected.length-1,expected.length]){
        assert.equal(k.laser_xcli_fix_io(missing,slice(0,supplied.length),slice(1,cap),base+80),0)
        calls++
        assert.equal(Number(memory.readBigInt64LE(base+80)),cap<expected.length?-1:expected.length)
        if(cap===expected.length)assert.equal(memory.subarray(address(1),address(1)+cap).toString(),expected)
    }
}

// The forest is serialized only at the typed boundary. Record numbers
// and ordinals are from the original Rust references in the HARVEST.
const [forests,identities]=JSON.parse(fs.readFileSync(new URL('schedule.json',import.meta.url)))
function word32(value){
    const part=Buffer.alloc(4)
    part.writeUInt32LE(value)
    return part
}
function textField(s){const t=Buffer.from(s);return Buffer.concat([word32(t.length),t])}
function loan(i,bytes){
    Buffer.from(bytes).copy(memory,address(i))
    return slice(i,bytes.length)
}
function verify(call,expected,cap=0,slot=7){
    memory.fill(0xcd,address(slot),address(slot)+cap+1)
    assert.equal(call(),0)
    calls++
    const n=Number(memory.readBigInt64LE(base+80))
    assert.equal(memory[address(slot)+cap],0xcd)
    if(typeof expected==='number'){assert.equal(n,expected);return}
    assert.equal(n,expected.length)
    assert.deepEqual(memory.subarray(address(slot),address(slot)+n),expected)
}
for(const [cwd,written,path,missing] of identities){
    function trial(reply,expected,work=256){
        const resolved=Buffer.from([47,97,255])
        function run(cap,target){
            verify(()=>k.laser_xcli_fix_identity(loan(0,Buffer.from(cwd)),loan(1,Buffer.from(written)),
                loan(2,resolved),reply,slice(3,work),slice(7,cap),base+80),target,cap)
        }
        if(typeof expected==='number'){run(256,expected);return}
        const bytes=Buffer.from(expected)
        if(bytes.length)run(bytes.length-1,-1)
        run(bytes.length,bytes)
    }
    trial(0,path)
    trial(0,-1,Buffer.byteLength(path)-1)
    trial(1,[47,97,255])
    trial(2,missing)
    trial(3,-2)
}
function schedule(s,answer,capacity=256){
    const buf=Buffer.from(s)
    const n=buf.length
    const words=(n+1)*4
    assert.ok(words*4<=65536)
    function test(dst,want,b=n,t=words,o=capacity){
        verify(()=>k.laser_xcli_fix_schedule(loan(0,buf),slice(1,b),slice(2,t),slice(3,o),slice(7,dst),base+80),want,dst)
    }
    if(typeof answer==='number'){test(1024,answer);return}
    const size=answer.length
    test(size,-1,n-1)
    test(size,-1,n,words-1)
    if(capacity)test(size,-1,n,words,capacity-1)
    test(size-1,-1)
    test(size,answer)
}
function grouping(g,work,answer){
    function test(dst,want,w=work){
        verify(()=>k.laser_xcli_fix_groups(loan(0,g),slice(1,w),slice(7,dst),base+80),want,dst)
    }
    if(typeof answer==='number'){test(1024,answer);return}
    if(work)test(answer.length,-1,work-1)
    test(answer.length-1,-1)
    test(answer.length,answer)
}
for(const [roots,dry,links,names,outcomes] of forests){
    const answer=[links.length,...links.flat(),names.length,...names.flatMap(x=>x.slice(0,4))]
    schedule(JSON.stringify(roots),Buffer.concat(answer.map(word32)),links.length*3)
    const loanData=[word32(names.length)]
    const groups=new Map()
    names.forEach(([, , ,level,,path],i)=>{
        loanData.push(word32(level),textField(path))
        if(level===0){
            if(!groups.has(path))groups.set(path,[])
            groups.get(path).push(i)
        }
    })
    const data=Buffer.concat(loanData)
    const lists=[word32(groups.size)]
    for(const indices of groups.values())lists.push(...[indices.length,...indices].map(word32))
    lists.push(word32(names.length))
    names.forEach(([, , ,level,,path],i)=>{
        if(level)lists.push(word32(0),textField(outcomes[i][4]))
        else lists.push(word32([...groups.keys()].indexOf(path)+1))
    })
    grouping(data,names.length*6,Buffer.concat(lists))
    grouping(data.subarray(0,-1),names.length*6,-2)
    grouping(Buffer.concat([data,word32(0)]),names.length*6,-2)
}
for(const s of ['[','{}','[{}]','[{"fixes":[{}]}]','[{"fixes":[{"action":{"kind":"edit"}}]}]'])schedule(s,-2)
grouping(Buffer.concat([word32(1),word32(3),word32(0)]),6,-2)

for(const cap of [0,1,2,3,4]){
    assert.equal(k.laser_xcli_fix_emit(0x1FAB4,slice(0,cap),base+80),0)
    assert.equal(memory.readUInt32LE(base+80),cap===4?4:0)
    calls++
}
memory.fill(0,address(2),address(2)+16)
schedule('[{}]',-2)
schedule('[{"fixes":{}}]',-2)
schedule('[{"fixes":[{"action":{"kind":"edit","files":[]}}]}]',-2)
grouping(word32(1),6,-2)

// An undersized pool takes precedence even if the first byte is
// malformed. The value parser itself never allocates in this case.
assert.equal(k.laser_xcli_fix_decode(loan(0,Buffer.from('?')),20,
    slice(1,15),slice(2,16),slice(7,0),base+80),0)
assert.equal(Number(memory.readBigInt64LE(base+80)),-1)
calls++
for(const [code,data,answer] of JSON.parse(fs.readFileSync('typed.json'))){
    function decode(kind,t,b,cap,expected){
        memory.fill(0xcd,address(7),address(7)+cap+1)
        const rc=k.laser_xcli_fix_decode(loan(0,data),kind,slice(1,t),slice(2,b),slice(7,cap),base+80)
        assert.equal(rc,0)
        assert.equal(Number(memory.readBigInt64LE(base+80)),expected)
        assert.equal(memory[address(7)+cap],0xcd)
        if(expected>0&&cap>=expected)assert.deepEqual(memory.subarray(address(7),address(7)+expected),Buffer.from(answer))
        calls++
    }
    decode(code,15,4096,4096,-1)
    decode(code,16,4096,4096,-1)
    decode(30,4096,4096,4096,0)
    if(answer.length)decode(code,4096,4096,answer.length-1,answer.length)
    decode(code,4096,4096,answer.length,answer.length)
}
const inputLines=fs.readFileSync(new URL('record-cases.jsonl',import.meta.url),'utf8').trim().split('\n')
// Closing a subsequent unrelated array must not extend the findings span.
inputLines.push(JSON.stringify([Array.from(Buffer.from('{"findings":[],"after":[3]}')),[0,12,14,0,0,0,0,0]]))
for(const line of inputLines){
    const [s,result]=JSON.parse(line)
    function select(b,t){
        const rc=k.laser_xcli_fix_records(loan(0,s),slice(1,b),slice(2,t),base+80)
        assert.equal(rc,0)
        calls++
        return Number(memory.readBigInt64LE(base+80))
    }
    assert.equal(select(1024,7),-1)
    if(result[0]>=16&&s.length)assert.equal(select(0,8),-1)
    assert.equal(select(1024,8),0)
    assert.deepEqual(memory.subarray(address(2),address(2)+32),Buffer.concat(result.map(word32)))
}
const messages=JSON.parse(fs.readFileSync(new URL('messages.json',import.meta.url)))
function malformed(path,tag,arg,detail,cap,want){
    verify(()=>k.laser_xcli_fix_malformed(loan(0,Buffer.from(path)),loan(1,Buffer.from(detail)),tag,arg,
        slice(7,cap),base+80),want,cap)
}
for(const [path,tag,arg,detail,payload] of messages){
    malformed(path,tag,arg,detail,0,-1)
    malformed(path,tag,arg,detail,payload.length-1,-1)
    malformed(path,tag,arg,detail,payload.length,Buffer.from(payload))
}
for(const tag of [0,5,15,36])malformed('-',tag,0,'',512,-2)
const standard=Buffer.from(messages[0][4])
const offset=8+standard.readUInt32LE(4)
const last=textField('there is no file at this path')
const mid=standard.subarray(offset,-last.length)
const stdinMessage=Buffer.concat([word32(1),textField('cannot read stdin'),mid,textField('denied')])
malformed('-',4,2,'denied',stdinMessage.length,stdinMessage)
function read(path,reply,count,words=5){
    const status=k.laser_xcli_fix_read(loan(0,Buffer.from(path)),reply,count,slice(1,words),base+80)
    calls++
    assert.equal(status,0)
    return Number(memory.readBigInt64LE(base+80))
}
for(const path of ['','-','--','x','-input']){
    for(const length of [0,1,65535,65536,65537,16777215,16777216,16777217,16777218]){
        const word=i=>memory.readUInt32LE(address(1)+4*i)
        memory.fill(0,address(1),address(1)+20)
        assert.equal(read(path,0,0,4),-1)
        assert.equal(read(path,1,0),-2)
        assert.equal(read(path,0,1),-2)
        const kind=path==='-'?2:1
        assert.equal(read(path,0,0),kind)
        assert.equal(word(4),kind)
        let op=read(path,0,0)
        assert.equal(op,3)
        assert.equal(read(path,0,65537),-2)
        assert.equal(read(path,3,1),-2)
        assert.equal(read(path,4,0),-2)
        assert.equal(read(path,3,0),3)
        let total=0
        while(op===3){
            const offered=Math.min(65536,16777217-total)
            assert.equal(word(2),offered)
            const n=Math.min(offered,length-total)
            op=read(path,0,n)
            total+=n
            assert.equal(word(1),total)
            assert.ok(total<=16777217)
            if(!n||total===16777217)assert.notEqual(op,3)
        }
        assert.equal(total,Math.min(16777217,length))
        if(kind===1){assert.equal(op,4);op=read(path,2,0)}
        assert.equal(op,0)
        assert.equal(word(0),5)
        assert.equal(word(2),0)
        assert.equal(word(3),length>16777216?4:0)
        assert.equal(read(path,0,0),-2)
    }
}
console.log(calls+checkNormalize(k)+checkController(k)+checkProjection(k)+checkNames(k)+checkAsked(k)+checkItem(k)+checkOutcome(k)+checkReason(k)+checkWritten(k))
