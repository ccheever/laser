import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(2)*65536
const m=Buffer.from(k.memory.buffer)
let calls=0
for(const name of Object.keys(k).filter(s=>s.startsWith('laser_test_xcli_'))){
    assert.equal(k[name](base),0,name)
    assert.equal(m[base],1,name)
    calls++
}
assert.equal(calls,Number(process.argv[2]))
function view(i,n){
    const p=base+32+8*i
    m.writeUInt32LE(start(i),p)
    m.writeUInt32LE(n,p+4)
    return p
}
const start=i=>base+512+8192*i
for (const [op,s] of [[3,'stty\0-g'],[4,['stty','-icanon','-echo','-isig','min','0','time','1'].join('\0')],[5,'stty'],[8,'CI'],[9,'EXACT_NON_INTERACTIVE']]){
    for(let n=0;n<=s.length+2;n++){
        m[start(0)+n]=233
        assert.equal(k.laser_xcli_term_args(op,view(0,n),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),n<s.length?-1:s.length)
        if(n>=s.length)assert.equal(m.toString('utf8',start(0),start(0)+s.length),s)
        assert.equal(m[start(0)+n],233)
        calls++
    }
}
for(const n of [0,1,2,3,4])for(const [task,op,pending,t,unix,saved,want] of [
    [0,0,0,0,0,0,10],[0,0,0,0,1,1,0],[3,0,0,0,0,0,10],[5,0,0,0,1,0,0],
    [2,1,1,0,1,0,0],[0,3,2,0,1,0,0],[4,10,10,4,1,0,0],[1,0,0,0,0,0,7]]){
    for (const [i,x] of [pending,saved,t,0].entries())m.writeUInt32LE(x,start(0)+i*4)
    assert.equal(k.laser_xcli_terminal(task,op,unix,1,1,view(0,n),base),0)
    assert.equal(m.readUInt32LE(base),n<4?0:want)
    calls++
}
for(const op of [0,3,4,5])for(const ok of [0,1])for(const yes of [0,1]){
    const s='xx é'
    const data=Buffer.from(s)
    data.copy(m,start(0))
    const wanted=!ok?(op===3?'cannot read terminal state with stty: ':'cannot enter raw terminal mode: ')+s:
        op===3?(yes?'':'stty -g failed: ')+s:yes?'':'stty failed to configure interactive mode'
    const length=Buffer.byteLength(wanted)
    for(let n=0;n<=length+1;n++){
        m[start(1)+n]=233
        assert.equal(k.laser_xcli_term_text(op,ok,yes,view(0,data.length),view(1,n),base),0)
        assert.equal(Number(m.readBigInt64LE(base)),op!==3 && op!==4?-2:n<length?-1:length)
        assert.equal(m[start(1)+n],233)
        calls++
    }
}
function put(i,s){
    const b=Buffer.from(s)
    b.copy(m,start(i))
    return view(i,b.length)
}
function words(i,values){
    for(const [j,v] of values.entries())m.writeBigUInt64LE(BigInt(v),start(i)+8*j)
    return view(i,values.length)
}
function num(result,expected){
    assert.equal(result,0)
    assert.equal(Number(m.readBigInt64LE(base)),expected)
    calls++
}
function flag(result,expected){
    assert.equal(result,0)
    assert.equal(Boolean(m[base]),expected)
    calls++
}
for(const [s,path] of [['',''],['/','/'],['.','.'],['./','.' ],['//p/./q//','/p/q'],['/foo/../b','/foo/../b'],['a///b/./..','a/b/..'],['/.../.x','/.../.x'],['./abc','./abc']]){
    for(let n=0;n<=s.length+1;n++){
        m[start(1)+n]=233
        num(k.laser_xcli_watch_path(put(0,s),view(1,n),base),n<s.length?-1:path.length)
        if(n>=s.length)assert.equal(m.toString('utf8',start(1),start(1)+path.length),path)
        assert.equal(m[start(1)+n],233)
    }
}
for(const [fn,s] of [[k.laser_xcli_watch_locale,'strings'],[k.laser_cli_surface_newer_rust,'.shells/surfaces.json']]){
    for(let n=0;n<=s.length+1;n++){
        num(fn(view(0,n),base),n<s.length?-1:s.length)
        if(n>=s.length)assert.equal(m.toString('utf8',start(0),start(0)+s.length),s)
    }
}
for(const length of [0,1,2,9,10,11,18])for(const n of [0,1,2,3])for(const tag of [0,1,2,3]){
    const data=Array(length).fill(0)
    const target=words(0,data),names=view(1,n),meta=words(2,[1,2,3,1,0,1])
    const expected=length<2||tag>2?-3:length<10?-1:n<2?-2:0
    m[start(1)+n]=233
    num(k.laser_xcli_watch_put(tag,put(3,'/f'),meta,target,names,base),expected)
    assert.equal(m[start(1)+n],233)
    if(expected<0)assert(m.subarray(start(0),start(0)+8*length).every(x=>!x))
    flag(k.laser_xcli_observe(tag,1,target,base),tag>0 && tag<=2 && length>=2)
}
for(const len of [0,1,5,6])for(const i of [0,1]){
    const meta=words(1,Array(len).fill(0))
    num(k.laser_xcli_watch_probe(i,1,meta,words(0,[1,0,0,0,1,0,0,0,0,0]),base),i||len<6?-1:0)
}
// The time payload is unspecified if the provider has no mtime.
num(k.laser_xcli_watch_put(0,put(3,'/f'),words(2,[1,7,5,0,3,9]),words(0,Array(10).fill(0)),view(1,2),base),0)
assert.equal(m.readBigUInt64LE(start(0)+64),0n)
assert.equal(m.readBigUInt64LE(start(0)+72),0n)
for(const [task,op,pending,stored,depth,f,s,n] of [
    [4,0,0,4,0,5,7,6],[0,19,19,0,0,5,7,6],[0,0,1,0,0,5,7,6],
    [2,8,8,2,0,5,7,6],[1,9,9,0,0,5,7,6],[2,11,11,2,1,5,7,5],
    [2,0,0,2,0,4,7,6],[2,0,0,2,0,5,6,6]]){
    for(const [i,x] of [pending,0,0,depth,stored].entries())m.writeUInt32LE(x,start(0)+4*i)
    assert.equal(k.laser_xcli_watch(task,op,0,0,0,1,put(1,'app'),words(2,Array(n).fill(0)),view(0,f),words(3,Array(s).fill(0)),base),0)
    assert.equal(m.readUInt32LE(base),0)
    calls++
}
for(const n of [0,1,31,32,33,40,64,96,512]){
    for(const room of [0,1,3,4,5,8]){
        for(const alias of [0,1]){
            const fields=['/p/a','/p/:x','/v/:a','a=x'].map((s,i)=>put(i,s))
            const expected=alias?'/v/:a':'/v/a'
            m[start(4)+n*4]=m[start(5)+room]=233
            const rc=k.laser_xcli_location(alias,...fields,view(4,n),view(5,room),base)
            num(rc,room<expected.length||(!alias && n<512)?-1:expected.length)
            if(m.readBigInt64LE(base)>=0n)assert.equal(m.toString('utf8',start(5),start(5)+expected.length),expected)
            assert.equal(m[start(4)+n*4],233)
            assert.equal(m[start(5)+room],233)
        }
    }
}
for(const doc of ['{"x":"a"}','[{"url":"a","document":"d"}]']){
    const n=doc.length
    for (const [a,b,c,d] of [[n,n,n,5],[n-1,n,n,5],[n,1,n,5],[n,n,1,5],[n,n,n,4]]){
        for(const [i,len] of [[1,a*4],[2,b],[3,c],[4,d*8]])m[start(i)+len]=233
        num(k.laser_xcli_routes(put(0,doc),view(1,a),view(2,b),view(3,c),view(4,d),base),a===n&&b===n&&c===n&&d===5?1:-1)
        for(const [i,len] of [[1,a*4],[2,b],[3,c],[4,d*8]])assert.equal(m[start(i)+len],233)
    }
}
let min=0
for(let n=32;n<=600;n++){
    const fields=['/p/a/b/c','/p/:x/:x/:x','/q/:z','z=x'].map((s,i)=>put(i,s))
    m[start(4)+n*4]=233
    const rc=k.laser_xcli_location(0,...fields,view(4,n),view(5,8),base)
    assert.equal(rc,0)
    const result=Number(m.readBigInt64LE(base))
    if(result===4 && !min)min=n
    num(rc,min?4:-1)
    if(min)assert.equal(m.toString('utf8',start(5),start(5)+4),'/q/c')
    assert.equal(m[start(4)+n*4],233)
}
assert.equal(min,271)
const invalid=Buffer.from([60,47,98,111,100,121,62,255])
const reload=n=>k.laser_xcli_reload(put(0,invalid),put(1,"x"),view(2,n),base)
assert.equal(reload(512),0)
const room=Number(m.readBigInt64LE(base))
calls++
for(let n=0;n<=room;n++){
    m[start(2)+n]=211
    num(reload(n),n<room?-1:room)
    assert.equal(m[start(2)+n],211)
}
function step(rc,want){
    assert.equal(rc,0)
    assert.equal(m.readUInt32LE(base),want)
    calls++
}
for(const [a,b,c] of [[8191,8192,8],[8192,8191,8],[8192,8192,7],[8192,8192,8]]){
    m.fill(0,start(4),start(4)+32)
    step(k.laser_xcli_http_next(0,0,80,view(0,0),view(1,a),view(2,b),view(4,c),base),a===8192&&b===8192&&c===8?1:0)
}
for(const [n,total,used,want] of [[8192,0,0,1],[8192,0,1,7],[5,32764,0,7],[1,32768,0,7],[1,32769,0,0]]){
    m.fill(0,start(4),start(4)+32)
    for (const [i,v] of [2,used,total].entries())m.writeUInt32LE(v,start(4)+4*i)
    step(k.laser_xcli_http_next(2,0,80,put(0,'x'.repeat(n)),view(1,8192),view(2,8192),view(4,8),base),want)
}
for(let n=0;n<7;n++){
    m.fill(0,start(4),start(4)+32)
    step(k.laser_xcli_asset(0,1,0,0n,put(0,'f'),view(1,0),view(2,0),view(4,n),base),n===6?1:0)
    m.fill(0,start(4),start(4)+32)
    step(k.laser_xcli_resolve(0,0,0,0,0,put(0,'/abc'),view(1,n),view(4,3),base),n<4?0:1)
    step(k.laser_xcli_serve(0,0,0,1,0,0,0,put(0,'GET'),view(1,0),view(2,0),view(4,n),view(5,0),base),n<4?0:1)
}
function scratch(...values){
    m.fill(0,start(4),start(4)+32)
    for(const [j,v] of values.entries())m.writeUInt32LE(v,start(4)+4*j)
}
for(const [op,seen,cursor,end,ok,want] of [[0,1,0,0,1,0],[1,1,3,2,1,0],[1,2,0,0,1,0],[1,1,0,0,0,0],[1,1,0,0,1,2],[7,7,0,0,1,0]]){
    scratch(seen,0,cursor,end)
    step(k.laser_xcli_asset(op,ok,0,0n,put(0,'ab'),view(1,0),view(2,0),view(4,6),base),want)
}
for(const [op,seen,width,n] of [[0,1,8,3],[1,2,8,3],[1,1,8,2],[7,7,8,3],[1,1,0,3],[4,4,6,3],[5,5,7,3],[6,6,16,3]]){
    scratch(seen)
    step(k.laser_xcli_resolve(op,0,0,0,0,put(0,'/abc'),view(1,width),view(4,n),base),0)
}
for(const [op,method,loc,n] of [[0,'POST','',2],[1,'GET','',3],[2,'HEAD','\r',0],[3,'GET','',32]]){
    scratch()
    step(k.laser_xcli_serve(op,200,0,1,0,0,1,put(0,method),view(1,0),put(2,loc),view(4,4),view(5,n),base),0)
}
for(const [op,last,size,value] of [[0,0,3,0],[1,0,4,0],[9,9,4,0],[0,0,4,65537],[2,2,4,65536]]){
    scratch(last)
    step(k.laser_xcli_server(op,value,1,view(4,size),base),0)
}
for(const [op,last,size,gen] of [[0,0,7,0n],[1,0,8,0n],[9,9,8,0n],[0,0,8,0xffffffffffffffffn]]){
    m.fill(0,start(4),start(4)+64)
    m.writeBigUInt64LE(BigInt(last),start(4))
    m.writeBigUInt64LE(gen,start(4)+8)
    step(k.laser_xcli_publish(op,0,0,view(4,size),base),0)
}
for(const [i,n,cap,want] of [[0,0,0,-1],[1,2,1,-1],[1,2,2,-1],[2,2,8,-2],[1,0,0,-2],[1,2,3,3]]){
    num(k.laser_xcli_summary(i,n,put(0,'x'),view(1,cap),base),want)
}
for(const [op,last,size] of [[1,0,7],[0,0,6],[3,3,7]]){
    scratch(last)
    step(k.laser_xcli_dev(op,put(0,"web"),0,0,0,0,1,view(4,size),base),0)
}
for(const [op,last,size] of [[14,15,7],[14,14,6],[22,22,7]]){
    scratch(last)
    step(k.laser_xcli_dev_once(op,1,0,view(4,size),base),0)
}
for(const [op,last,size] of [[16,0,7],[16,16,6],[90,90,7]]){
    scratch(last)
    step(k.laser_xcli_dev_step(op,1,0,0n,view(4,size),base),0)
}
for(let n=0;n<=255;n++){
    const expected=JSON.stringify({url:"u",host:"ios",rebuilds:42,simulator:{udid:"id",name:"x",runtime:"a"},interactive:true})
    m[start(5)+n]=244
    num(k.laser_xcli_dev_result(1,1,1,1,42n,put(0,"u"),put(1,"ios"),put(2,"id"),put(3,"x"),put(4,"a"),view(5,n),base),n<expected.length?-1:expected.length)
    assert.equal(m[start(5)+n],244)
}
step(k.laser_xcli_dev_line(0,0n,view(0,0),view(1,0),view(2,0),view(3,0),base),4294967294)
for(const [op,last,size] of [[0,1,2],[0,0,1],[8,8,2]]){
    scratch(last)
    step(k.laser_xcli_sim(op,0,0,0,0,view(0,0),view(4,size),base),0)
}
num(k.laser_xcli_sim_pick(1,1,put(0,'1'),view(4,2),base),-1)
function runnerWords(...values){
    m.fill(0,start(4),start(4)+72)
    for(const [j,v] of values.entries())m.writeBigUInt64LE(BigInt(v),start(4)+8*j)
}
const max64=(1n<<64n)-1n
for(const [task,op,last,size,generation] of [[0,0,0,6,0],[3,0,0,7,0],[1,2,1,7,0],[1,16,16,7,0],[0,0,0,7,max64],[1,12,12,7,0]]){
    runnerWords(last,1,generation)
    step(k.laser_xcli_mac(task,op,1,0,view(4,size),base),0)
}
for(const [task,op,last,initial,size,generation,pid,want] of [
    [0,0,0,0,8,0,0n,0],[4,0,0,0,9,0,0n,0],[1,2,1,1,9,0,0n,0],
    [1,2,2,0,9,0,0n,0],[1,19,19,1,9,0,0n,0],[0,6,6,0,9,max64,0n,0],
    [0,6,6,0,9,max64-1n,0n,7],[0,11,11,0,9,1,4294967297n,0],
    [0,11,11,0,9,1,4294967296n,16]]){
    runnerWords(last,generation,1,0,0,0,initial)
    step(k.laser_xcli_dev_ios(task,op,1,0,pid,view(4,size),base),want)
}
runnerWords(11,1,1,0,0,1,0)
step(k.laser_xcli_dev_ios(0,11,1,0,91n,view(4,9),base),16)
// Compare raw path retention and compaction failures across the ABI.
const probeRows=words(0,Array(10).fill(0))
const probes=view(1,10)
num(k.laser_xcli_watch_record(0,put(3,'/f'),put(4,'/f'),words(2,[1,5,4,0,0,0]),probeRows,probes,base),0)
num(k.laser_xcli_watch_spelling(0,probeRows,probes,base),2*4294967296)
num(k.laser_xcli_watch_spelling(1,probeRows,probes,base),0)
flag(k.laser_xcli_watch_retire(probeRows,probes,view(2,9),view(3,12),base),false)
flag(k.laser_xcli_watch_retire(probeRows,probes,view(2,10),view(3,1),base),false)
words(0,Array(10).fill(0))
num(k.laser_xcli_watch_record(1,put(3,'/f'),view(4,0),view(2,0),probeRows,probes,base),0)
num(k.laser_xcli_watch_spelling(0,probeRows,probes,base),6)
console.log(calls)
