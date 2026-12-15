import assert from 'node:assert/strict'
import fs from 'node:fs'
const read = file => fs.readFileSync(new URL(file, import.meta.url))
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(24)*65536
const mem=Buffer.from(k.memory.buffer), result=base+128
const start=i=>base+512+131072*i
function slice(i,size,buf){
    const p=base+8*i
    mem.writeUInt32LE(start(i),p)
    mem.writeUInt32LE(size,p+4)
    if(buf) buf.copy(mem,start(i))
    return p
}
const loan=(i,buf)=>slice(i,buf.length,buf)
function pack(args){
    const parts=args.map(s=>Buffer.from(s))
    const b=Buffer.alloc(4+8*parts.length+parts.reduce((n,p)=>n+p.length,0))
    b.writeUInt32LE(args.length)
    let i=4+4*args.length
    parts.forEach((p,j)=>{
        b.writeUInt32LE(i,4+j*4)
        b.writeUInt32LE(p.length,i)
        p.copy(b,i+4)
        i+=4+p.length
    })
    return b
}
let calls=0
function invoke(name,...args){
    mem.fill(0,result,result+8)
    assert.equal(k['laser_xcli_'+name](...args,result),0,name)
    calls++
    return Number(mem.readBigInt64LE(result))
}
const state=slice(4,4096), row=slice(5,2048)
const line=args=>slice(2,invoke('line',loan(1,pack(args)),slice(2,8192)))
const grammar={real:read('../../oracle/grammar.bin')}
for(const name of ['hosts','unit','custom']) grammar[name]=read(name+'.bin')
for(const item of read('cases.jsonl').toString().trim().split('\n')){
    const [name,args,history,expected]=JSON.parse(item)
    const g=loan(0,grammar[name]), l=line(args)
    if(name==='real' && args.length===1 && args[0]==='hepl'){
        const want = Buffer.from(expected).subarray(8)
        const n=invoke('unknown_verb',g,l,1,row,slice(6,8192))
        assert.equal(n,want.length)
        assert.deepEqual(mem.subarray(start(6),start(6)+n),want)
        assert.equal(invoke('unknown_verb',g,l,1,slice(9,0),slice(6,8192)),-1)
        assert.equal(invoke('parse',g,l,slice(3,0),state,slice(9,0),slice(6,8192)),-1)
    }
    if(history.length){
        const n=invoke('parse',g,l,slice(3,0),state,row,slice(6,8192))
        assert(n>=8)
        assert.equal(mem.readUInt32LE(start(6)),2)
    }
    const a=[g,l,loan(3,Buffer.from(history)),state,row]
    for (const size of [0,expected.length-1,expected.length]){
        const n=invoke('parse',...a,slice(6,size))
        assert.equal(n,expected.length,JSON.stringify(args))
    }
    assert.deepEqual(mem.subarray(start(6),start(6)+expected.length),Buffer.from(expected),JSON.stringify(args))
}
const [lines,near]=JSON.parse(read('line.json'))
for(const [args,text,spans,end,whole,without,changed] of lines){
    const l=line(args), n=spans.length
    assert.equal(mem.subarray(start(2)+4+4*n,start(2)+mem.readUInt32LE(l+4)).toString(),text)
    for(const [i,r] of [...spans,end].entries()){
        assert.equal(invoke('span',l,i,i,slice(7,4)),1)
        assert.deepEqual([0,1,2,3].map(j=>mem.readUInt32LE(start(7)+4*j)),[r.start,r.end,r.line,r.column])
    }
    const argv=['exact',...args]
    for(const name of [...args,'absent','']){
        const i=argv.lastIndexOf(name)
        assert.equal(invoke('target_at',l,loan(8,Buffer.from(name))),i>=2?i:argv.length-1)
    }
    for(const [drop,index,want] of [[[1,3,5],0xffffffff,without],[[],n-1,changed]]){
        drop.forEach((x,i)=>mem.writeUInt32LE(x,start(7)+4*i))
        const len=invoke('edit_line',l,slice(7,drop.length),index,loan(8,Buffer.from('東京')),slice(6,8192))
        assert.deepEqual(mem.subarray(start(6),start(6)+len),pack(want).subarray(4+want.length*4))
    }
}
for(const [w,names,expected] of near){
    assert.equal(invoke('nearest',loan(1,Buffer.from(w)),loan(2,pack(names)),row),expected??-1)
}
const shortLine = line(['x'])
for(const [a,b,length] of [[3,0,4],[0,3,4],[0,0,3]]) {
    assert.equal(invoke('span',shortLine,a,b,slice(7,length)),0)
}
assert.equal(invoke('nearest',loan(1,Buffer.from('abc')),loan(2,pack(['abc'])),slice(5,3)),-2)
assert.equal(invoke('nearest',loan(1,Buffer.from('abc')),loan(2,pack(['abc'])),slice(5,4)),0)
console.log(calls)
