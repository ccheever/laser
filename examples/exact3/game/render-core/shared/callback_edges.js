const assert = require("node:assert/strict");
const fs = require("node:fs");
const {exports:k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("tests.wasm")));
const row=k.memory.grow(1)*65536, out=row+24, dst=row+32, span=row+48;
const bytes=new Uint8Array(k.memory.buffer,row,48), data=new DataView(k.memory.buffer);
data.setUint32(span,dst,true);
data.setUint32(span+4,1,true);
assert.equal(k.laser_rc_hook_install(row,1,out),0);
assert.equal(k.laser_rc_hook_pending(row,2n,span,out),0);
assert.equal(data.getBigUint64(dst,true),2n);
const before=bytes.slice();
assert.equal(k.laser_rc_hook_install(row,2,out),4);
for (let count of [0,2]) {
    data.setUint32(span+4,count,true);
    assert.equal(k.laser_rc_hook_pending(row,1n,span,out),4);
    assert.deepEqual(bytes,before);
}
