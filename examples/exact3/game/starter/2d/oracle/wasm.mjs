import fs from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync("port.wasm"));
const p=Number(k.__heap_base.value);
k.memory.grow(1);
const mem=new Uint32Array(k.memory.buffer,p);
mem.set([p+16,3]);
assert.equal(k.laser_st_tick(0,0,4,0,0,0,1,p,p+8),0);
assert.equal(mem[2],7);
assert.deepEqual([...mem.slice(4,6)],[4,4]);
for (const [at,target,stride,left,right,x,goal,bits] of [
  [-2147483648,0,4,0,0,2147483644,0,0x4c000000],
  [0,2147483647,1,0,1,-4,-160,0xbd800000],
  [0,-2147483648,1,1,0,4,160,0x3d800000],
  [-2147483648,-2147483648,255,1,0,2147483644,160,0x4c000000],
  [2147483647,-160,0,0,0,-2147483645,-160,0xcc000000]
]) {
  assert.equal(k.laser_st_tick_release(at,target,stride,0,left,0,right,p,p+8),0);
  assert.deepEqual([mem[2],mem[4]|0,mem[5]|0,mem[6]],[3,x,goal,bits]);
}
