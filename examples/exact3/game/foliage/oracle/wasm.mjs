import fs from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync("port.wasm"));
const p=Number(k.__heap_base.value);
k.memory.grow(1);
const mem=new Uint32Array(k.memory.buffer,p);
for(let c=0;c<=4;c++){
 assert.equal(k.laser_fl_new(c,p),0);
 assert.equal(mem[0],Number(c<=3));
}
// Cloud and shadow are empty. Terrain supplies 891 bytes of road WGSL.
assert.equal(k.laser_fl_source_size(0,0,p),0);
assert.equal(new DataView(k.memory.buffer).getBigUint64(p,true),13416n);
mem.set([p+48,0,p+64,13416]);
assert.equal(k.laser_fl_source(p,p,p+8,p+16),0);
assert.equal(mem[4],1);
assert.equal(new TextDecoder().decode(new Uint8Array(k.memory.buffer,p+64+894,21)),"struct FoliagePayload");
