const fs = require("node:fs");
const assert = require("node:assert/strict");
const name = process.argv[2];
const lib = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync((process.argv[3]||name)+".wasm"))).exports;
const base = lib.memory.grow(16)*65536;
const buf = Buffer.from(lib.memory.buffer);
const cases = fs.readFileSync(name+".vectors");
let count=0;
for(let p=0;p<cases.length;count++){
    const op=cases.readUInt32LE(p), n=cases.readUInt32LE(p+4), m=cases.readUInt32LE(p+8);
    p+=12;
    const dest=base+64+n, work=(dest+4099)&~3;
    assert(work+16384<=buf.length);
    [base+64,n,dest,4096,work,4096].forEach((v,j)=>buf.writeUInt32LE(v,base+j*4));
    cases.copy(buf,base+64,p,p+n);
    p+=n;
    assert.equal(lib['laser_pa_'+name ](op&0x3fffffff,base,base+8,base+16,base+24),0,'status '+count);
    assert.equal(buf.readUInt32LE(base+24),op>>>30===2?0xfffffffe:op>>>30===1?0xfffffffd:m,'length '+count);
    if (process.argv[3]==="production" && name==="delivery" && (op===2 || op===6)) {
        assert.equal(m,1);
        assert.equal(buf[dest],0,"production authority "+count);
    } else {
        assert.deepEqual(buf.subarray(dest,dest+m),cases.subarray(p,p+m),'case '+count);
    }
    p+=m;
}
console.log(count)
