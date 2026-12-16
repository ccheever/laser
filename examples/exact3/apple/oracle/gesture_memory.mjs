
// Run the same module with two host pages and one allocator page.
// Cross-module arena loans exclude linker flags. Set just the maximum
// of the exported memory in a second in-memory copy of the artifact.
const original=readFileSync(process.argv[2])
const page=65536
const initial=new WebAssembly.Instance(new WebAssembly.Module(original)).exports.memory.buffer.byteLength
function limitMemory(wasm) {
    let pos=8
    function size(){
        let n=0, scale=1
        for(;;){
            const byte=wasm.readUInt8(pos++)
            n+=(byte&127)*scale
            if(byte<128)return n
            scale*=128
        }
    }
    while(pos<wasm.length){
        const start=pos
        const id=wasm[pos++]
        const length=size()
        const end=pos+length
        if(id===5){
            assert.equal(size(),1)
            const flags=size()
            assert.ok(flags===0||flags===1)
            const min=size()
            assert.equal(min*page,initial)
            assert.ok(min+3<128)
            if(flags===1)assert.ok(size()>=min+3)
            assert.equal(pos,end)
            return Buffer.concat([wasm.subarray(0,start),Buffer.from([5,4,1,1,min,min+3]),wasm.subarray(end)])
        }
        pos=end
    }
    assert.fail('missing memory section')
}
for(const [moduleBytes,expected] of [[original,1],[limitMemory(original),2]]){
    const {instance:{exports:e}}=await WebAssembly.instantiate(moduleBytes)
    const addr=e.memory.grow(2)*page
    assert.equal(addr,initial)
    new Uint8Array(e.memory.buffer,addr,page+1).fill(97)
    const descriptor=addr+page+8, out=descriptor+8
    const view=new DataView(e.memory.buffer)
    view.setUint32(descriptor,addr,true)
    view.setUint32(descriptor+4,page+1,true)
    assert.equal(e.laser_gesture_lead_append(descriptor,out),0)
    assert.equal(new DataView(e.memory.buffer).getUint32(out,true),expected)
}
