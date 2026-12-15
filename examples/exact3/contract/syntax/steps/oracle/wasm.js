const fs = require('node:fs'), assert = require('node:assert/strict')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const heap=api.memory.grow(256)*65536
const mem=Buffer.from(api.memory.buffer,heap)
const data=fs.readFileSync('calls.bin')
let p=0, count=0
function word(){const n=data.readUInt32LE(p);p+=4;return n}
function bytes(){const n=word();p+=n;return data.subarray(p-n,p)}
while (p<data.length) {
    const op=word(), pos=word(), occurrence=word(), status=word(), value=word(), n=word()
    const inputs=[bytes(),bytes(),bytes(),bytes()]
    const expected=Array.from({length:9},bytes)
    let off=160
    const ptr=[]
    function loan(unit,size,b){
        const index=ptr.length
        ptr.push(off)
        mem.writeUInt32LE(heap+off,index*8)
        mem.writeUInt32LE(size,index*8+4)
        if(b)b.copy(mem,off)
        off+=(size*unit+7)&~7
        return heap+index*8
    }
    const args=inputs.map((b,i)=>loan(i?1:4,b.length/(i?1:4),b))
    for (const [unit,size] of [[4,8],[4,n],[8,n],[4,n],[1,n],[4,n],[1,2*n],[4,n],[1,2*n],[4,n],[4,n]]) args.push(loan(unit,size))
    assert(off<=mem.length)
    assert.equal(api.laser_cs_steps_parse(op,pos,occurrence,...args,heap+128),0)
    assert.equal(mem.readUInt32LE(128),status,String(count))
    assert.equal(mem.readUInt32LE(132),value,String(count))
    expected.forEach((b,i)=>assert.deepEqual(mem.subarray(ptr[i+4],ptr[i+4]+b.length),b,String(count)))
    count++
}
assert(p===data.length && count>0)
console.log(count,'wasm calls passed')
const vectors=fs.readFileSync('launch.txt','utf8').trimEnd().split('\n').map(l=>l.split(' '))
let pairs=0
for(const [a,x,m,h,w,bits] of vectors){
    assert.equal(api.laser_cs_is_launch(+a,heap+80),0)
    assert.equal(mem[80],Number(w==='true'))
    function slice(i,s){
        const b=Buffer.from(s,'hex')
        const off=128+i*4096
        mem.writeUInt32LE(heap+off,i*8)
        mem.writeUInt32LE(b.length,i*8+4)
        b.copy(mem,off)
        return heap+i*8
    }
    for(const [j,[b,y,n,g]] of vectors.entries()){
        assert.equal(api.laser_cs_same_launch(+a,slice(0,x),slice(1,m),Number(h==='true'),+b,slice(2,y),slice(3,n),Number(g==='true'),heap+80),0)
        assert.equal(mem[80],Number(bits[j]))
        pairs++
    }
}
console.log(pairs,'wasm pairs passed')
