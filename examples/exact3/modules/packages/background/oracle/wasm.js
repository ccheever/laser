const fs = require('node:fs')
const assert = require('node:assert/strict')
const x = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('bg.wasm'))).exports
x.memory.grow(2)
const view = new DataView(x.memory.buffer)
const base = x.__heap_base.value
const ret = base+64
function slice(i,src) {
    const handle=base+i*8
    const data=base+128+i*8192
    const buf=Buffer.from(x.memory.buffer,data,8192)
    const bytes=src===undefined ? buf : Buffer.from(src)
    assert(bytes.length<=buf.length)
    if (src!==undefined) bytes.copy(buf)
    view.setUint32(handle,data,true)
    view.setUint32(handle+4,bytes.length,true)
    return handle
}
function read(i,n) {
    assert(n<=8192)
    return Buffer.from(x.memory.buffer,base+128+i*8192,n).toString()
}
function call(name,...args) {
    view.setBigUint64(ret,0n,true)
    assert.equal(x['laser_bg_'+name](...args,ret),0,name)
    return view.getUint32(ret,true)
}
const rows=JSON.parse(fs.readFileSync('wasm.json','utf8'))
for(const [kind,...row] of rows) {
    const value=row.pop()
    if(kind==='redirect') {
        call(kind,slice(0,Buffer.from(row[0],'hex')),slice(1,Buffer.from(row[1],'hex')))
        assert.equal(view.getBigUint64(ret,true),BigInt(value))
    } else if(kind==='host') {
        let state=''
        for(const [input,answer,steps] of value) {
            let cmd=input
            for(const [tag,completion,request] of steps) {
                let args=[slice(0,state),slice(1,cmd)]
                if(tag) {
                    assert.equal(JSON.parse(cmd)[0],tag)
                    if(tag==='admit') assert.equal(cmd,request)
                    args.push(slice(2,completion))
                }
                const m=call(tag?'door':'native',...args,slice(3),slice(4),slice(5))
                const n=view.getUint32(ret+4,true)
                if (n) state=read(4,n)
                cmd=read(5,m)
            }
            assert.equal(cmd,answer)
        }
    } else {
        let args=[]
        if (row.length) args.push(slice(0,row[0]))
        if(kind==='validate') args.push(BigInt(row[1]))
        if(kind==='step') args.push(slice(1),slice(2))
        const n=call(kind,...args,slice(4))
        assert.equal(read(4,n),value)
    }
}
if (x.laser_bg_private) assert.equal(call('private'),0)
console.log(rows.length+' wasm32 vectors passed')
