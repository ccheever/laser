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
