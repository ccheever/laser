const fs = require('node:fs')
const assert = require('node:assert/strict')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const heap = api.memory.grow(32)*65536
const mem = Buffer.from(api.memory.buffer,heap)
let cursor, header
function reset() {cursor=256; header=0}
function loan(bytes,unit=1) {
    const b=typeof bytes==='number'?Buffer.alloc(bytes*unit):bytes
    mem.writeUInt32LE(heap+cursor,header)
    mem.writeUInt32LE(b.length/unit,header+4)
    b.copy(mem,cursor)
    const p=heap+header
    cursor+=(b.length+15)&~7
    header+=8
    return p
}
function read(p){return mem.readUInt32LE(p-heap)-heap}
function word(p,i=0){return mem.readUInt32LE(read(p)+4*i)}
function call(name,...args){
    assert.equal(api['laser_cs_'+name](...args,heap+128),0)
    return mem.readUInt32LE(128)
}
const data=s=>Buffer.from(s,'hex')
const inputs=fs.readFileSync('observed.txt','utf8').split('\n').filter(Boolean)
let count=0
for (const line of inputs) {
    reset()
    const [op,...v]=line.split(' ')
    const s=loan(data(v[0]))
    if(op==='P'){
        const state=loan(3,4), keep=loan(64,4)
        mem.writeUInt32LE(+v[1],read(state))
        assert.equal(call('migrate',1,loan(data(v[2])),loan(data(v[3]),4),s,loan(0),state,keep),+v[4])
        assert.deepEqual(mem.subarray(read(keep),read(keep)+4*word(state,1)),data(v[5]))
    } else if(op==='W') {
        const args=[s,...v.slice(1,5).map(x=>loan(data(x),4)),loan(data(v[5]))]
        const info=loan(2,4), dst=loan(4096)
        const rc=call('mg_press',...args,info,dst)
        assert.equal(rc,+v[7])
        assert.deepEqual(mem.subarray(read(dst),read(dst)+word(info)),data(v[9]))
        if(rc===2){
            const a=word(info,1)
            for(const [j,k] of [2,3,4,15].entries())assert.equal(word(args[2],a+k),data(v[8]).readUInt32LE(j*4))
        }
    } else if(op==='A') {
        const trace=loan(128,4),dst=loan(4096)
        const n=call('apply_edits',s,loan(data(v[1]),4),loan(data(v[2])),1,trace,dst)
        assert.equal(n,data(v[4]).length)
        assert.deepEqual(mem.subarray(read(dst),read(dst)+n),data(v[4]))
        assert.deepEqual(mem.subarray(read(trace),read(trace)+data(v[3]).length),data(v[3]))
    } else {
        assert.equal(op,'R')
        const rows=loan(128,4),text=data(v[2])
        const n=call('retired_edits',s,loan(data(v[1]),4),loan(text),rows)
        assert.equal(n,data(v[3]).length/12)
        const changes=[]
        for(let j=0;j<n;j++){
            const x=text.subarray(word(rows,4*j+2),word(rows,4*j+3))
            changes.push(x)
            for(const [i,value] of [word(rows,4*j),word(rows,4*j+1),x.length].entries())
                assert.equal(value,data(v[3]).readUInt32LE(12*j+i*4))
        }
        assert.deepEqual(Buffer.concat(changes),data(v[4]))
    }
    count++
}
for(const line of fs.readFileSync('ids','utf8').trimEnd().split('\n')){
    reset()
    const [id,a,b]=line.split('\t')
    const s=loan(Buffer.from(id))
    assert.equal(call('is_retired',s)&255,Number(a==='true'))
    assert.equal(call('is_slate_legacy',s)&255,Number(b==='true'))
    count++
}
assert(count>0)
console.log(count)

// Private protocol edges and capacity retries are outside the public Rust API.
function words(values){
    const b=Buffer.alloc(4*values.length)
    values.forEach((v,i)=>b.writeUInt32LE(v,i*4))
    return loan(b,4)
}
const none=0xffffffff
function edits(bytes,spans,changes,capacity,marks,visit=true){
    reset()
    return call('apply_edits',loan(Buffer.from(bytes)),words(spans),loan(Buffer.from(changes)),+visit,loan(marks,4),loan(capacity))
}
assert.equal(edits('a',[1,1,1,2,1],'Z',1,8),1)
assert.equal(edits('a',[1,1,1,2,1],'Z',0,8),none)
for(let i=0;i<8;i++)assert.equal(edits('a',[1,1,1,2,1],'Z',1,i),none)
assert.equal(edits('a',[1,1,1,2,1],'Z',1,0,false),1)
assert.equal(edits('a',[1,1,1,1,0],'',1,8),1)
assert.equal(edits('é',[1,1,1,2,0],'',2,8),none)
assert.equal(edits('a',[1,1,1,2,1],'é',3,8),none)
assert.equal(edits('a',[1,1,1,2,0,1,1,1,2,0],'',4,12),none)
for(const row of [[1],[0,1,1,1,0],[1,0,1,1,0],[1,1,2,1,0],[1,2,1,1,0],[1,1,1,3,0],[1,1,1,1,1]])
    assert.equal(edits('a',row,'',3,8),none)
assert.equal(edits([255],[],'',1,0),none)
assert.equal(edits('a',[],[255],1,0),none)
assert.equal(edits('a',[],'x',2,0),none)
reset()
const range=words([0,0,1,2,1,1,1,1,1,1,1,2,none,none,0])
const src=loan(Buffer.from('é')), replacement=loan(Buffer.from('xy'))
assert.equal(call('retired_edits',src,range,replacement,loan(11,4)),none)
const published=loan(12,4)
assert.equal(call('retired_edits',src,range,replacement,published),3)
assert.deepEqual(Array.from({length:12},(_,j)=>word(published,j)),[0,0,0,1,0,0,1,2,0,2,2,2])

function driver(reply,slate,changed,failed,expected){
    reset()
    const state=words([slate,0,changed])
    const rc=call('migrate',reply,loan(Buffer.from('x')),words(failed?[1]:[]),loan(Buffer.from('a')),loan(Buffer.from('b')),state,loan(1,4))
    assert.equal(rc,expected)
    if(reply===3)assert.equal(word(state,2),1)
}
for(const s of [0,1]){
    driver(0,s,0,false,1)
    driver(2,s,0,false,1)
    driver(3,s,0,false,4)
    driver(4,s,0,false,5)
    driver(5,s,0,false,s?6:8)
    driver(6,s,0,false,7)
    for(const r of [7,8])for(const fail of [false,true])driver(r,s,0,fail,fail?11:12)
    for(const r of [4,5])for(const c of [0,1])driver(r,s,c,true,c?9:s?10:11)
    driver(9,s,0,true,s?10:11)
    driver(10,s,0,true,11)
    driver(99,s,0,true,none)
}
reset()
const clipped=loan(4,4)
assert.equal(call('retired_edits',loan(Buffer.from('é')),words([1,none,1,none,0]),loan(0),clipped),1)
assert.deepEqual([word(clipped,0),word(clipped,1)],[2,2])

// A malformed document with the token loan truncated at the list name
// must refuse without publishing or indexing a missing attribute.
for(const line of inputs) {
    const [op,...v]=line.split(' ')
    if(op!=='W' || !data(v[0]).toString().includes('list listStyle="plain" appearance="auto"'))continue
    reset()
    const args=[loan(data(v[0])),...v.slice(1,4).map(x=>loan(data(x),4)),loan(0,4),loan(data(v[5]))]
    assert.equal(call('mg_press',...args,loan(2,4),loan(4096)),none)
    break
}
