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
    const base = wasm.memory.grow(512) * 65536;
    const mem = new Uint8Array(wasm.memory.buffer);
    const words = new Uint32Array(wasm.memory.buffer);
    const next = () => {const v=bytes.readUInt32LE(cursor);cursor+=4;return v;};
    const descriptor = (i,ptr,len) => {
        words[(p>>2)+i*2]=ptr;
        words[(p>>2)+i*2+1]=len;
        return p+i*8;
    };
    descriptor(0,base,6400000);
    let cursor=0,count=0,failed=0;
    while (cursor<bytes.length) {
        const op=next(),status=next(),code=next();
        let dst=base+25600000;
        const args=[];
        for (let i=1;i<=5;i++) {
            const len=next();
            mem.set(bytes.subarray(cursor,cursor+len),dst);
            args.push(descriptor(i,dst,len));
            dst+=len;
            cursor+=len;
        }
        const st=wasm.laser_loc_compare(p,op,status,code,...args,p+64);
        if (st || words[(p+64)>>2]) {
            if (failed++<4) console.log("FAIL",count,op,st,words[(p+64)>>2]);
        }
        count++;
    }
    console.log("vectors",count-failed,"matched",failed,"failed");
    if (failed) process.exitCode=1;
}
