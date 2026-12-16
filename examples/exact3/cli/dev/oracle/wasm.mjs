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
console.log(calls)
