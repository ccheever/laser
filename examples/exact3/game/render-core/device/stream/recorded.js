// The inputs omit every source command and the shader bytes. The
// unmodified Rust encodings are used only after Wasm finishes.
const fs=require("node:fs"), assert=require("node:assert/strict");
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("module.wasm"))).exports;
const base=api.memory.grow(4)*65536;
const heap=Buffer.from(api.memory.buffer);
const u32=(at,n)=>heap.writeUInt32LE(n,at);
const load=at=>heap.readUInt32LE(at);
let count=0, modules=0, commands=0, wire=0, sources=0;
for(const row of fs.readFileSync("rows","utf8").trim().split("\n")){
    const [id,n,at,size]=row.split(" ").map(Number);
    const file=ext=>fs.readFileSync(id+"."+ext);
    let p=base;
    function alloc(len){
        const old=p;
        p+=Math.ceil(len/16)*16;
        assert(p<=heap.length);
        heap.fill(0,old,p);
        return old;
    }
    function slice(data,stride=1){
        const ptr=alloc(8), dst=alloc(data.length);
        data.copy(heap,dst);
        u32(ptr,dst);
        u32(ptr+4,data.length/stride);
        return ptr;
    }
    const handles=alloc(16), state=alloc(32), shader=alloc(12), result=alloc(8);
    const slots=slice(Buffer.alloc(3*16),16);
    const cmd=slice(file("commands")), bytes=slice(file("arena"));
    const text=slice(file("source")), key=slice(Buffer.alloc(0));
    const c=load(cmd+4), b=load(bytes+4), out=slice(Buffer.alloc(32+c+b));
    assert.equal(load(text+4),size);
    u32(handles,1);
    u32(handles+4,1<<20);
    if(size){
        u32(handles+4,(1<<20)+4);
        u32(state,4);
        u32(state+8,at);
        for(const [cap,space,status] of [[at+23,b,112],[c,size-1,113],[c,b,0]]){
            u32(cmd+4,cap);
            u32(bytes+4,space);
            const before=Buffer.from(heap.subarray(base,p));
            assert.equal(api.laser_rc_module_push(handles,slots,state,cmd,bytes,text,key,0,shader,result),0);
            assert.equal(load(result),status);
            if(status){
                before.writeUInt32LE(status,result-base);
                assert(heap.subarray(base,p).equals(before));
            }
        }
        assert.equal(load(state),5);
        assert.equal(load(state+8),at+24);
        assert.equal(load(state+12),size);
        assert.deepEqual([0,4,8].map(i=>load(shader+i)),[4,(1<<20)+4,1]);
        modules++;
    }
    u32(state,n);
    u32(state+8,c);
    u32(state+12,b);
    for(const live of [0,1]){
        const s=alloc(32);
        heap.copy(heap,s,state,state+32);
        assert.equal(api.laser_rc_module_frame(s,cmd,bytes,out,live,result),0);
        assert.equal(load(result),0);
        const packet=heap.subarray(load(out),load(out)+load(out+4));
        assert(packet.equals(file(live ? "live" : "egpu")),row);
        if(live){
            assert.equal(api.laser_rc_module_decide(handles,slots,s,1,result),0);
            assert.equal(heap[result],1);
            assert.equal(load(handles+12),0);
        }
    }
    commands+=n;
    wire+=32+c+b;
    sources+=size;
    count++;
}
console.log(JSON.stringify({count,modules,commands,wire,sources}));
