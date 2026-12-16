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
console.log(calls)
