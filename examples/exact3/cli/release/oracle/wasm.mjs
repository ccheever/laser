import assert from 'node:assert/strict'
import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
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
for (const [kind,s,answer] of JSON.parse(fs.readFileSync('verify.json'))){
    assert.ok(answer.length<8191)
    const inp=loan(0,s), n=Buffer.byteLength(s)
    if (kind==='argv'){
        verify(dst=>k.laser_xcli_replay(inp,slice(1,n),dst,base+128),answer)
        if(n) assert.equal(call(k.laser_xcli_replay(inp,slice(1,n-1),slice(9,8192),base+128)),-1)
    }else for (const fn of [k.laser_xcli_verify,k.laser_xcli_wait]){
        verify(dst=>fn(inp,slice(1,n),slice(2,n),dst,base+128),answer)
        for (let i=0;i<2;i++)
            assert.equal(call(fn(inp,slice(1,n-i),slice(2,n-1+i),slice(9,8192),base+128)),-1)
    }
}
for(const [label,bits,phase,age,has,code,reason,remedy,answer] of JSON.parse(fs.readFileSync('update.json'))){
    const args=[loan(1,code),loan(2,reason),loan(3,remedy)]
    const info=[...Array.from({length:6},(_,i)=>bits>>i&1),phase,age,has]
    info.forEach((v,i)=>mem.writeUInt32LE(v,at(0)+4*i))
    const update=(dst,n=9)=>k.laser_xcli_update(slice(0,n),...args,dst,base+128)
    verify(dst=>update(dst),answer)
    assert.equal(call(update(slice(9,8192),8)),-2,label)
    mem.writeUInt32LE(3,at(0)+24)
    assert.equal(call(update(slice(9,8192))),-2,label)
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('why.json'))){
    const expected=v.pop()
    if(kind==='revision'){
        const [root,src,installed,compiled,data,phase]=v
        const request=(dst,reply=phase)=>k.laser_xcli_revision(loan(0,root),loan(1,src),loan(2,data),Number(installed),Number(compiled),reply,dst,base+128)
        verify(dst=>request(dst),expected)
        assert.equal(call(request(slice(9,512),3)),-2)
    }else if(kind==='route'){
        const [s,h,p]=v
        verify(dst=>k.laser_xcli_why(loan(0,s),Number(h),Number(p),dst,base+128),expected)
    }else{
        const [s,answer,ok]=v
        const finish=(dst,pack=2048,text=2048)=>k.laser_xcli_why_result(loan(0,s),loan(1,answer),Number(ok),slice(2,pack),slice(3,text),dst,base+128)
        verify(dst=>finish(dst),expected)
        if(ok){
            assert.equal(call(finish(slice(9,4096),0)),-1)
            assert.equal(call(finish(slice(9,4096),2048,0)),-1)
        }
    }
}
for(const [kind,...args] of JSON.parse(fs.readFileSync('setup.json'))){
    const answer=args.pop()
    if(kind==='signing'){
        verify(dst=>k.laser_xcli_signing_unavailable(loan(0,args[0]),dst,base+128),answer)
    }else if(kind==='setup'){
        const [tag,check,bits]=args
        for(let i=0;i<4;i++)mem.writeUInt32LE(bits>>i&1,at(1)+4*i)
        const run=(dst,flags=4,size=1024)=>k.laser_xcli_setup(loan(0,tag),Number(check),slice(1,flags),slice(2,size),dst,base+128)
        verify(dst=>run(dst),answer)
        assert.equal(call(run(slice(9,2048),3)),-2)
        assert.equal(call(run(slice(9,2048),4,0)),-1)
    }else{
        const [apple,bits]=args, result=Buffer.from(answer)
        const state=mem.subarray(at(1),at(1)+24)
        state.fill(0)
        let found=0,p=0
        const step=(cap,len=6)=>call(k.laser_xcli_setup_probe(Number(apple),found,slice(1,len),slice(9,cap),base+128))
        assert.equal(step(128,5),-1)
        while(p<result.length-16){
            const n=result.readUInt32LE(p+8)
            if(n){
                const before=Buffer.from(state)
                assert.equal(step(n-1),-1)
                assert.deepEqual(state,before)
            }
            mem[at(9)+n]=0xdc
            assert.equal(step(n),n)
            assert.equal(mem[at(9)+n],0xdc)
            assert.deepEqual(state.subarray(0,8),result.subarray(p,p+8))
            assert.deepEqual(mem.subarray(at(9),at(9)+n),result.subarray(p+12,p+12+n))
            found=bits>>state.readUInt32LE(0)&1
            assert.equal(found,result.readUInt32LE(p+12+n))
            p+=16+n
        }
        assert.equal(step(0),0)
        assert.equal(state.readUInt32LE(),8)
        assert.deepEqual(state.subarray(8),result.subarray(p))
        assert.equal(step(0),-2)
        state.writeUInt32LE(0)
        state.writeUInt32LE(3,4)
        assert.equal(step(128),-2)
    }
}
for(const [label,info,raw,l,r,a,b,packet,result] of JSON.parse(fs.readFileSync('push.json'))){
    const callPush=(dst,flags=info,words=256,stage=2048,parsed=1024,verdict=1024)=>{
        flags.forEach((v,i)=>mem.writeUInt32LE(v,at(0)+4*i))
        return k.laser_xcli_push(slice(0,flags.length),loan(1,raw),loan(2,l),loan(3,r),loan(4,a),loan(5,b),
            loan(6,packet),slice(7,words),slice(8,stage),slice(10,parsed),slice(11,verdict),dst,base+128)
    }
    verify(dst=>callPush(dst),result)
    const run=(...args)=>call(callPush(slice(9,2048),...args))
    assert.equal(run(info.slice(0,6)),-2,label)
    assert.equal(run([...info.slice(0,4),0,1,0]),-2,label)
    if(info[0]){
        assert.equal(run(info,9+Buffer.byteLength(raw)),-1,label)
        assert.equal(run(info,256,0),-1,label)
    }
    assert.equal(run(info,256,2048,0),-1,label)
    if(info[6])assert.equal(run(info,256,2048,1024,0),-1,label)
    if(info[6]&&info[4]===2){
        for(const cut of [0,11,12,packet.length-1]){
            const code=k.laser_xcli_push(slice(0,7),loan(1,raw),loan(2,l),loan(3,r),loan(4,a),loan(5,b),
                loan(6,packet.slice(0,cut)),slice(7,256),slice(8,2048),slice(10,1024),slice(11,1024),slice(9,2048),base+128)
            assert.equal(call(code),-2,label)
        }
    }
}
for(const [kind,label,...args] of JSON.parse(fs.readFileSync('symbols.json'))){
    const answer=args.pop()
    if(kind==='read'){
        const [fault,symbols,error,target,archive,phase]=args
        const read=(d,p=phase)=>k.laser_xcli_symbolicate(loan(0,fault),loan(1,symbols),loan(2,error),
            Number(target),Number(archive),p,d,base+128)
        verify(d=>read(d),answer)
        assert.equal(call(read(slice(9,1024),4)),-2,label)
        continue
    }
    const [info,ids,number,release,code,bundle,binary,wantBundle,wantBinary,keys,places]=args
    function words(i,v){
        v.forEach((x,j)=>mem.writeUInt32LE(x,at(i)+4*j))
        return slice(i,v.length)
    }
    const lookup=(dst,{control=info,sites=ids,index=keys,frames=places,slots=16,tmp=256}={})=>
        k.laser_xcli_symbols(words(0,control),words(1,sites),BigInt(number),loan(2,release),loan(3,code),
            loan(4,bundle),loan(5,binary),loan(6,wantBundle),loan(7,wantBinary),loan(8,index),loan(10,frames),
            slice(11,slots),slice(12,tmp),dst,base+128)
    verify(dst=>lookup(dst),answer)
    const run=options=>call(lookup(slice(9,2048),options))
    assert.equal(run({control:info.slice(0,4)}),-2,label)
    assert.equal(run({control:[5,...info.slice(1)]}),-2,label)
    if(bundle!==wantBundle || binary!==wantBinary)continue
    assert.equal(run({control:[...info.slice(0,4),9]}),-2,label)
    if(info[0]!==1)assert.equal(run({sites:[1,2]}),-2,label)
    if(info[0]===4)assert.equal(run({control:[4,0,3,0,0]}),-2,label)
    if(answer[0]>=11)continue
    assert.equal(run({tmp:0}),-1,label)
    if(ids.length)assert.equal(run({slots:ids.length-1}),-1,label)
    if(keys.length){
        assert.equal(run({slots:ids.length}),-1,label)
        assert.equal(run({index:keys.slice(0,-1)}),-2,label)
        assert.equal(run({frames:places.slice(0,-1)}),-2,label)
        assert.equal(run({frames:places.concat(0)}),-2,label)
        const invalid=Buffer.from(places)
        invalid.writeUInt32LE(2,12+invalid.readUInt32LE(0))
        assert.equal(run({frames:invalid}),-2,label)
        invalid.writeUInt32LE(0xffffffff,0)
        assert.equal(run({frames:invalid}),-2,label)
    }
}
for(const count of [0,1,4294967295]) for(const cut of [0,1]){
    const session=at(8), walk=slice(9,2)
    mem.fill(90,session,session+24)
    call(k.laser_xcli_migration_open(session,count,cut,walk,base+128))
    assert.equal(mem[base+128],Number(count!==0))
    assert.equal(mem.readUInt32LE(at(9)),count)
    assert.equal(mem.readUInt32LE(at(9)+4),cut)
    const absent=4294967295
    assert.deepEqual([...new Uint32Array(mem.buffer,session,6)],count
        ? [absent,3,absent,1,absent,2] : Array(6).fill(0x5a5a5a5a))
}
for(const [label,inventory,prior,root,trace,expected] of JSON.parse(fs.readFileSync('migration.json'))){
    const files=at(10),span=at(11)
    const paths=trace.slice(1).filter((row,i)=>trace[i][7]===4).map(row=>Buffer.from(row[4]))
    const slots=slice(6,paths.length)
    call(k.laser_xcli_files_begin(files))
    assert.equal(mem.readBigUInt64LE(files),0n)
    // Both stores may be exactly full, including the initial zero
    // capacity used by the adapter. Neither retry can change state.
    for(const [count,capacity] of [[1,0],[0,1],[0,0]]){
        call(k.laser_xcli_files_push(files,slice(6,count),slice(7,capacity),loan(8,'p'),base+128))
        assert.equal(mem[base+128],0)
        assert.equal(mem.readBigUInt64LE(files),0n)
    }
    slice(6,paths.length)
    let used=0
    for (const [j,name] of paths.entries()){
        const next=used+name.length
        if (name.length){
            call(k.laser_xcli_files_push(files,slots,slice(7,next-1),loan(8,name),base+128))
            assert.equal(mem[base+128],0)
            assert.equal(mem.readUInt32LE(files),j)
            assert.equal(mem.readUInt32LE(files+4),used)
        }
        call(k.laser_xcli_files_push(files,slots,slice(7,next),loan(8,name),base+128))
        assert.equal(mem[base+128],1)
        assert.equal(mem.readUInt32LE(files),j+1)
        assert.equal(mem.readUInt32LE(files+4),next)
        used=next
    }
    assert.equal(mem.readUInt32LE(files),trace.at(-1)[2])
    for(let j=paths.length;j>=0;--j){
        call(k.laser_xcli_files_select(files,slots,j,span))
        assert.equal(mem[span+8],Number(j<paths.length))
        if(j<paths.length){
            const a=mem.readUInt32LE(span),b=mem.readUInt32LE(span+4)
            assert.deepEqual(mem.subarray(at(7)+a,at(7)+b),paths[j])
        }
    }
    const st=mem.subarray(at(4),at(4)+32)
    st.fill(0)
    for(const [words,reply,listed,truncated,file,source,data,op] of trace){
        function step({r=reply,bytes=data,width=8,lines=words[1],cap=words[7]}={}){
            const guard=at(9)+cap
            mem[guard]=0xcd
            const result=call(k.laser_xcli_migrate(Number(inventory),Number(prior),r,listed,Number(truncated),
                loan(0,root),loan(1,file),loan(2,source),loan(3,bytes),
                slice(4,width),slice(5,lines),slice(9,cap),base+128))
            assert.equal(mem[guard],0xcd)
            return result
        }
        const before=Buffer.from(st)
        const used=st.readUInt32LE(4)
        const prefix=Buffer.from(mem.subarray(at(5),at(5)+used))
        assert.equal(step({width:7}),-2,label)
        assert.equal(step({r:3}),-2,label)
        if(!op)assert.equal(step({cap:expected.length-1}),-1,label)
        if(words[1]>used)assert.equal(step({lines:words[1]-1}),-1,label)
        if(st.readUInt32LE()===2 || reply===2)assert.equal(step({bytes:[1]}),-2,label)
        assert.deepEqual(st,before)
        assert.deepEqual(mem.subarray(at(5),at(5)+used),prefix)
        assert.equal(step(),op,label)
        words.forEach((v,i)=>assert.equal(st.readUInt32LE(4*i),v,label))
        if(!op){
            assert.deepEqual(mem.subarray(at(9),at(9)+expected.length),Buffer.from(expected))
            assert.equal(step(),-2,label)
        }
    }
}
for(const [tag,left,right,packet] of JSON.parse(fs.readFileSync('receipt.json'))){
    const tagged=(s,i)=>{
        const state=loan(0,tag===2?s:[]),native=loan(1,tag===3?s:[])
        for(const cap of [s.length,s.length+1]){
            assert.equal(k.laser_xcli_push_receipt(state,native,loan(2,[]),loan(6,[]),slice(i,cap),base+128),0)
            calls++
            assert.equal(mem.readUInt32LE(base+128),cap===s.length?0:cap)
        }
        assert.deepEqual(mem.subarray(at(i),at(i)+s.length+1),Buffer.from([tag,...s]))
        return slice(i,s.length+1)
    }
    const a=tagged(left,3),b=tagged(right,4)
    for(const n of [0,packet.length-1,packet.length]){
        assert.equal(k.laser_xcli_push_pair(tag+1,a,b,slice(5,n),base+128),0)
        calls++
        assert.equal(mem.readUInt32LE(base+128),n===packet.length?n:0)
    }
    assert.deepEqual(mem.subarray(at(5),at(5)+packet.length),Buffer.from(packet))
}
function host(stamp,sim,explicit,answers,fetched,size,len) {
    const b=Buffer.alloc(answers.length*4)
    answers.forEach((a,i)=>b.writeUInt32LE(a,i*4))
    loan(0,b)
    return call(k.laser_xcli_host_pack(+stamp,+sim,+explicit,slice(0,answers.length),BigInt(fetched),slice(1,size),slice(2,len),base+128))
}
for(const [stamp,sim,explicit,answers,fetched,words,text] of JSON.parse(fs.readFileSync('host.json'))){
    for(const size of [3,4]){
        for(const len of new Set([0,Math.max(0,text.length-1),text.length])){
            const short=size<4||len<text.length
            const got=host(stamp,sim,explicit,answers,fetched,size,len)
            assert.equal(got,short?-1:text.length)
            if(short)continue
            assert.deepEqual([0,1,2,3].map(i=>mem.readUInt32LE(at(1)+i*4)),words)
            assert.deepEqual(mem.subarray(at(2),at(2)+text.length),Buffer.from(text))
        }
    }
}
for(const answers of [[0,0],[8]])assert.equal(host(1,0,0,answers,0,4,128),-2)
for(const [tag,host,profile,identity,dir,detail,info,expected] of JSON.parse(fs.readFileSync("build.json"))){
    const invoke=(dst,flags=info,words=256,stage=2048,parsed=1024)=>{
        flags.forEach((value,i)=>mem.writeUInt32LE(value,at(0)+4*i))
        return k.laser_xcli_build(loan(1,tag),loan(2,host),loan(3,profile),loan(4,identity),loan(5,dir),loan(6,detail),
            slice(0,flags.length),slice(7,words),slice(8,stage),slice(10,parsed),dst,base+128)
    }
    verify(dst=>invoke(dst),expected)
    assert.equal(call(invoke(slice(9,2048),info.slice(0,9))),-2)
    assert.equal(call(invoke(slice(9,2048),[...info.slice(0,9),8])),-2)
    if(info[1]&&expected[0]!==0)assert.equal(call(invoke(slice(9,2048),info,9+profile.length)),-1)
}
for(const [phase,found,answer] of [[0,false,'Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk'],[1,false,'Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk']]){
    const bytes=Buffer.from(answer)
    for(const cap of [0,bytes.length-1,bytes.length]){
        const n=call(k.laser_xcli_build_sdk(phase,+found,slice(9,cap),base+128))
        assert.equal(n,cap<bytes.length?-1:bytes.length+2)
        if(n>0)assert.deepEqual(mem.subarray(at(9),at(9)+bytes.length),bytes)
    }
}
for(const [phase,found,want] of [[1,1,1],[2,1,1],[2,0,0],[3,0,-2]])
    assert.equal(call(k.laser_xcli_build_sdk(phase,found,slice(9,0),base+128)),want)
assert.equal(k.laser_xcli_web_measure(base+128),0)
assert.equal(mem.readUInt32LE(base+128),1)
calls++
for (const [event,step,status,done,time,line] of JSON.parse(fs.readFileSync('step.json'))) {
    const expected=Buffer.from(line)
    const n=expected.length
    const state=at(10)
    for (const [cap,tmp] of [[n,0],[0,768],[n-1,768],[n,768],[n+1,768]]) {
        mem.fill(0,state,state+12)
        mem[at(9)+cap]=0x99
        const len=call(k.laser_xcli_step_line(loan(0,event),loan(1,step),loan(2,status??''),
            Number(done),Number(status!==null),Number(time!==null),BigInt(time??0),
            slice(8,tmp),slice(9,cap),state,base+128))
        assert.equal(mem[at(9)+cap],0x99)
        if (!tmp || cap<n) {
            assert.equal(len,-1)
            assert.equal(mem.readUInt32LE(state),0)
            continue
        }
        assert.equal(len,n)
        assert.deepEqual(mem.subarray(at(9),at(9)+len),expected)
        assert.equal(mem.readUInt32LE(state),6)
        for (const op of [7,8]) {
            call(k.laser_xcli_step_finish(state,base+128))
            assert.equal(mem.readUInt32LE(base+128),op)
            assert.equal(mem.readUInt32LE(state),op)
        }
    }
}
for(const [req,detail,answer] of JSON.parse(fs.readFileSync('sign.json')))
    verify(d=>k.laser_xcli_sign_action(req,loan(0,detail),d,base+128),answer)
for(const [unsigned,mac,expected] of [[1,1,0],[1,0,0],[0,1,1],[0,0,2]]) {
    call(k.laser_xcli_sign_choice(unsigned,mac,base+128))
    assert.equal(mem.readUInt32LE(base+128),expected)
}
for (const reply of [4,5,0xffffffff])
    assert.equal(call(k.laser_xcli_sign_action(reply,loan(0,''),slice(9,128),base+128)),-2)
for (const [op,flags,raw,dest,mode,path,detail,apk,permit,answers,want] of JSON.parse(fs.readFileSync('android.json'))) {
    const state=at(11)
    flags.forEach((v,i)=>mem.writeUInt32LE(v,at(0)+4*i))
    call(k.laser_xcli_android_begin(slice(0,10),loan(1,raw),state))
    for (const reply of answers) {
        call(k.laser_xcli_android_reply(state,reply,loan(6,apk),base+128))
        assert.equal(mem[base+128],1)
    }
    assert.equal(mem.readUInt32LE(state),op)
    verify(d=>k.laser_xcli_android_packet(state,loan(2,dest),loan(3,mode),loan(4,path),
        loan(5,detail),loan(6,apk),Number(permit),d,base+128),want)
}
// The CLI uses the direct profile. Check the remaining ABI choices
// on the same successful state, including an exact digest loan.
for (const [op,flags,raw,dest,mode,path,detail,apk,permit,answers,want] of JSON.parse(fs.readFileSync('android.json'))) {
    if(op!==9)continue
    const state=at(11)
    flags.forEach((v,i)=>mem.writeUInt32LE(v,at(0)+4*i))
    call(k.laser_xcli_android_begin(slice(0,10),loan(1,raw),state))
    for(const reply of answers)call(k.laser_xcli_android_reply(state,reply,loan(6,apk),base+128))
    const packet=(cap,allowed)=>call(k.laser_xcli_android_packet(state,loan(2,dest),loan(3,mode),
        loan(4,path),loan(5,detail),loan(6,apk),Number(allowed),slice(9,cap),base+128))
    mem.fill(0,at(9),at(9)+65)
    assert.equal(packet(64,permit),-1)
    assert.deepEqual(mem.subarray(at(9),at(9)+64),Buffer.from(want.slice(0,64)))
    assert.equal(mem[at(9)+64],0)
    assert.ok(packet(8192,!permit)>68)
    const len=mem.readUInt32LE(at(9)+64)
    assert.equal(JSON.parse(mem.subarray(at(9)+68,at(9)+68+len)).permits_native_code_ota,!permit)
    for (const off of [9,10]) {
        assert.equal(mem[state+off],1)
        mem[state+off]=0
        assert.equal(packet(8192,permit),-2)
        mem[state+off]=1
    }
    break
}
// End Android requests
for(const [raw,text] of JSON.parse(fs.readFileSync('stderr.json'))) {
    const expected=Buffer.from(text)
    verify(d=>k.laser_xcli_android_stderr(loan(0,raw),slice(1,8192),d,base+128),expected)
    if(expected.length)assert.equal(call(k.laser_xcli_android_stderr(loan(0,raw),slice(1,0),slice(9,8192),base+128)),-1)
}
for (const [, , rows] of fs.readFileSync('ios.jsonl','utf8').trim().split('\n').map(s=>JSON.parse(s))) {
    for (const [info,sdk,profile,dir,code,msg,doc,product,failed,packet] of rows) {
        info.forEach((n,i)=>mem.writeUInt32LE(n,at(0)+4*i))
        const args=[sdk,profile,dir,code,msg,doc,product].map((s,i)=>loan(i+1,s))
        verify(dst=>k.laser_xcli_ios_build(slice(0,info.length),...args,failed,dst,base+128),packet)
    }
}
for (const [, , rows] of fs.readFileSync('mac.jsonl','utf8').trim().split('\n').map(s=>JSON.parse(s))) {
    for (const [info,tag,profile,identity,notary,product,packet] of rows) {
        info.forEach((n,i)=>mem.writeUInt32LE(n,at(0)+4*i))
        const args=[tag,profile,identity,notary,product].map((s,i)=>loan(i+1,s))
        verify(dst=>k.laser_xcli_macos(slice(0,info.length),...args,dst,base+128),packet)
    }
}
function publication(step,reply,index,n,off,warning){
    mem.fill(0,at(11),at(11)+36)
    const commit=size=> {
        call(k.laser_xcli_provider_commit(step,reply,slice(index,size),slice(11,9),slice(12,3),base+128))
        return mem[base+128]
    }
    assert.equal(commit(n-1),0)
    assert.equal(mem.readUInt32LE(at(11)+24),0)
    assert.equal(commit(n),1)
    assert.deepEqual([...new Uint32Array(mem.buffer,at(12),3)],[8,off,off+4])
    assert.deepEqual([...new Uint32Array(mem.buffer,at(11)+24,2)],[1,warning])
    assert.equal(commit(n),0)
}
for (const [status,doc,text] of fs.readFileSync('success.jsonl','utf8').trim().split('\n').map(s=>JSON.parse(s))) {
    const u=JSON.parse(doc)
    const number=key=>BigInt(doc.match(new RegExp('"'+key+'":([0-9]+)'))[1])
    const reply=base+176
    for(const step of [5,6]) {
        const callWith=cap=>call(k.laser_xcli_update_success(step,status,loan(0,u.previous),
            loan(1,u.toolchain),loan(2,u.commit),number('sequence'),number('head_age_seconds'),
            number('head_future_seconds'),Number(u.head_age_warning),slice(9,cap),reply,base+128))
        const start=8+Buffer.byteLength(doc)
        const edge=start+4+320+Buffer.byteLength(u.previous)+Buffer.byteLength(u.toolchain)
        mem.fill(0,reply,reply+16)
        assert.equal(callWith(edge-1),-1)
        assert.equal(mem.readUInt32LE(reply+4),0)
        const n=callWith(edge)
        assert.equal(n,start+4+Buffer.byteLength(text))
        assert.deepEqual([0,4,8,12].map(i=>mem.readUInt32LE(reply+i)),[step,4,start,Number(u.head_age_warning)])
        publication(step,reply,9,n,start,Number(u.head_age_warning))
        assert.equal(mem.toString('utf8',at(9)+8,at(9)+start),doc)
        assert.equal(mem.toString('utf8',at(9)+start+4,at(9)+n),text)
    }
}
{
    const st=base+176
    mem.fill(0,st,st+24)
    for (const [slot,phase] of [[12,2],[16,4]]) {
        call(k.laser_xcli_archive_advance(st,slot,0,base+128))
        assert.equal(mem[base+128],1)
        assert.equal(mem.readUInt32LE(st+20),phase)
    }
    mem.fill(0,at(0),at(0)+12)
    for(const [n,expected] of [[20,2],[21,0]]) {
        call(k.laser_xcli_archive_site(4,9,loan(1,''),loan(2,'f'),42,3,0,loan(3,''),
            slice(0,3),slice(4,4),slice(5,n),base+128))
        assert.equal(mem.readInt32LE(base+128),expected)
    }
    assert.equal(mem.readUInt32LE(at(4)),9)
    assert.equal(mem.readUInt32LE(at(5)+5),42)
    assert.equal(mem.readUInt32LE(at(0)+8),1)
}
for (const [step,parts,doc,text] of JSON.parse(fs.readFileSync('catalog.json'))) {
    mem.fill(0,at(0),at(0)+28)
    const reply=base+176
    mem.fill(0,reply,reply+16)
    for(const [op,count,flag,version,fields,v] of parts) {
        v.forEach((word,i)=>mem.writeBigUInt64LE(BigInt(word),at(1)+i*8))
        call(k.laser_xcli_catalog_append(op,step,count,flag,version,...fields.map((f,i)=>loan(i+2,f)),
            slice(1,5),slice(0,7),slice(6,2048),slice(7,512),reply,base+128))
        assert.equal(mem.readInt32LE(base+128),0)
        assert.equal(mem.readUInt32LE(reply),op===3?step:0)
    }
    const off=mem.readUInt32LE(reply+8)
    publication(step,reply,6,mem.readUInt32LE(at(0)),off,0)
    assert.equal(mem.toString('utf8',at(6)+8,at(6)+off),doc)
    assert.equal(mem.toString('utf8',at(6)+off+4,at(6)+mem.readUInt32LE(at(0))),text)
}
for (const [kind,raw,expected] of JSON.parse(fs.readFileSync('verify.json'))) {
    if (kind!=='replays') continue
    const doc=JSON.parse(raw), rows=base+176
    mem.fill(0,rows,rows+16)
    mem.fill(0,at(0),at(0)+24)
    const read=i=>mem.readUInt32LE(at(0)+4*i)
    const published=[]
    for(let steps=0; ;steps++) {
        assert.ok(steps<4096)
        const list=doc?.[['claims','properties'][read(0)]], claim=list?.[read(1)]
        const inputs=claim?.counterexample?.inputs
        const cell=[null,claim?.verdict,claim?.fact,inputs?.[read(4)]][read(2)]
        const items=read(2)===0?list:inputs
        call(k.laser_xcli_session_step(rows,slice(0,6),Array.isArray(items)?items.length:0,
             loan(1,typeof cell==='string'?cell:''),slice(2,2048),slice(3,4096),base+128))
        const next=mem.readInt32LE(base+128)
        const committed=mem.readUInt32LE(rows)
        if(committed){
            const packet=mem.subarray(at(3),at(3)+committed)
            const first=packet.readUInt32LE(0)+8
            published.push(Buffer.from(packet.subarray(0,first)))
            mem.fill(0,at(4),at(4)+8)
            let offset=first
            for(let i=0;i<packet.readUInt32LE(first-4);i++){
                call(k.laser_xcli_session_next(rows,slice(3,committed),slice(4,2),slice(5,3),base+128))
                assert.equal(mem[base+128],1)
                const [why,from,to]=new Uint32Array(mem.buffer,at(5),3)
                assert.equal(why,first-4)
                assert.equal(from,offset)
                published.push(Buffer.from(packet.subarray(from,to)))
                offset=to
            }
            assert.equal(offset,committed)
            assert.equal(mem.readUInt32LE(rows),0)
        }
        if(next===0) break
        assert.equal(next,1)
    }
    assert.deepEqual(Buffer.concat(published),Buffer.from(expected))
}
{
    const state=base+176
    mem.fill(0,state,state+20)
    for (const [slot,op] of [[12,1],[16,2]]) {
        call(k.laser_xcli_lookup(state,1,0,slot,base+128))
        assert.equal(mem.readUInt32LE(base+128),op)
    }
}
for (const [doc,events] of JSON.parse(fs.readFileSync('records.json'))) {
    mem.fill(0,at(0),at(0)+16)
    const {steps,publication:p}=JSON.parse(doc)
    mem.fill(0,at(7),at(7)+20)
    for(const [op,fields,flags,v] of events) {
        const step=steps[mem.readUInt32LE(at(7)+4)]
        call(k.laser_xcli_receipt_field(base+176,steps.length,step?.inputs.length??0,
             Object.keys(p?.selection??{}).length,!!p,!!p?.plan_replaced_in_place,
             p?.live_plan_revision!==undefined,slice(7,5),base+128))
        assert.equal(mem.readUInt32LE(base+128),op)
        if(op===8) assert.equal(mem.readUInt32LE(at(7)+16),flags)
        v.forEach((word,i)=>mem.writeBigUInt64LE(BigInt(word),at(1)+i*8))
        call(k.laser_xcli_record_append(op,...fields.map((f,i)=>loan(i+2,f)),flags,
             slice(1,4),slice(0,4),slice(6,2048),base+128))
        assert.equal(mem.readInt32LE(base+128),0)
    }
    assert.equal(mem.toString('utf8',at(6),at(6)+mem.readUInt32LE(at(0))),doc)
}

console.log(calls)
