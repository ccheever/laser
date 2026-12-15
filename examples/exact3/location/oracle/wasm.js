const fs = require("node:fs");
const moduleBytes = fs.readFileSync(process.argv[2]);
const wasm = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const p = wasm.memory.grow(1) * 65536;
let tests = 0;
for (const [name, test] of Object.entries(wasm)) {
    if (process.argv[4] || !name.startsWith("laser_test_loc_")) continue;
    const status = test(p);
    if (status !== 0 || new Uint8Array(wasm.memory.buffer)[p] !== 1)
        throw Error(name + " status " + status);
    tests++;
}
if (!process.argv[4] && !tests) throw Error("missing test exports");
if (tests) console.log(tests + " Wasm tests passed");
if (process.argv[3]) {
    const bytes = fs.readFileSync(process.argv[3]);
    // Keep the ABI descriptors on their own page. On growth every JS view
    // must be rebound and the inputs copied after the new workspace.
    const base = wasm.memory.buffer.byteLength;
    let capacity = 6400000, retries = 0;
    const next = () => {const v=bytes.readUInt32LE(cursor);cursor+=4;return v;};
    let cursor=0,count=0,failed=0;
    while (cursor<bytes.length) {
        const op=next(),status=next(),code=next();
        const fields=[];
        let size=0;
        for (let i=0;i<5;i++) {
            const len=next();
            if (cursor+len>bytes.length) throw Error("truncated vector");
            fields.push(bytes.subarray(cursor,cursor+len));
            cursor+=len;
            size+=len;
        }
        for (;;) {
            let dst=base+4*capacity;
            const need=dst+size;
            if (need>2**32) throw Error("loan exceeds wasm32 address space");
            const missing=need-wasm.memory.buffer.byteLength;
            if (missing>0) wasm.memory.grow(Math.ceil(missing/65536));
            const mem=new Uint8Array(wasm.memory.buffer);
            const words=new Uint32Array(wasm.memory.buffer);
            const descriptor = (i,ptr,len) => {
                words[(p>>>2)+i*2]=ptr;
                words[(p>>>2)+i*2+1]=len;
                return p+i*8;
            };
            descriptor(0,base,capacity);
            const args=fields.map((field,i)=>{
                mem.set(field,dst);
                const arg=descriptor(i+1,dst,field.length);
                dst+=field.length;
                return arg;
            });
            const st=wasm.laser_loc_compare(p,op,status,code,...args,p+64);
            const answer=words[(p+64)>>>2];
            if (!st && answer===1 && words[(base>>>2)+1]) {
                capacity*=2;
                retries++;
                continue;
            }
            if (st || answer) {
                if (failed++<4) console.log("FAIL",count,op,st,answer);
            }
            break;
        }
        count++;
    }
    console.log("vectors",count-failed,"matched",failed,"failed");
    console.log("capacity retries",retries);
    if (failed || !count) process.exitCode=1;
}
