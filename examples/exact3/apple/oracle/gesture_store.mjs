
// Additional coverage for store.lsrk
for (const [key, count] of [['cues',8193],['commits',1024]]) {
    for (const [data, expected] of [[original,1],[limitMemory(original),2]]) {
        const {instance:{exports:e}}=await WebAssembly.instantiate(data)
        const addr=e.memory.grow(2)*page
        const bytes=count*8, descriptor=addr+bytes, out=descriptor+8
        new Uint8Array(e.memory.buffer,addr,bytes).fill(97)
        const view=new DataView(e.memory.buffer)
        view.setUint32(descriptor,addr,true)
        view.setUint32(descriptor+4,count,true)
        assert.equal(e['laser_gesture_lead_'+key](descriptor,out),0,key)
        assert.equal(new DataView(e.memory.buffer).getUint32(out,true),expected,key)
    }
}
