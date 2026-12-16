const assert = require("node:assert/strict");
const fs = require("node:fs");
const {exports:k}=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("tests.wasm")));
const p=k.memory.grow(1)*65536,out=p+16;
const mem=new DataView(k.memory.buffer);
assert.equal(k.laser_rc_device_epoch(4294967295,p),0);
assert.equal(k.laser_rc_device_restore(p,0,out),0);
assert.equal(mem.getUint32(out,true),4294967295);
const before=new Uint8Array(k.memory.buffer,p,12).slice();
for (const [gen,rgba,bgra,seed,code] of [[0,0,0,0,1],[4294967295,1,0,0,2],[0,0,1,1,0]]) {
    assert.equal(k.laser_rc_device_retarget(p,gen,rgba,bgra,seed,out),0);
    assert.equal(mem.getUint32(out,true),code);
    assert.deepEqual(new Uint8Array(k.memory.buffer,p,12),before);
}
