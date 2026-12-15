import fs from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync("port.wasm"));
const p=Number(k.__heap_base.value);
k.memory.grow(1);
for(const [nx,nz,n,r] of [[0,1,0,1],[256,256,66049,0],[65537,1,0,2],[1,1,3,3],[1,1,4294967300,3]]){
  assert.equal(k.laser_hf_count(nx,nz,BigInt(n),p),0);
  assert.equal(new Uint32Array(k.memory.buffer,p,1)[0],r);
}
// Wasm slices are passed by address, with pointer and element count.
const size=257*257, n=65536*6;
k.memory.grow(48);
const u=new Uint32Array(k.memory.buffer), base=p/4;
const h=p+32, xyz=h+size*4, tri=xyz+size*12;
u.set([h,size,xyz,size*3,tri,n],base);
assert.equal(k.laser_hf_mesh(256,256,-128,-128,1,1,p,p+8,p+16,p+24),0);
assert.equal(u[base+6],0);
assert.equal(u[tri/4+n-1],size-258);
assert.equal(k.laser_hf_read(p+8,p+16,p+24),0);
assert.equal(u[base+6],257);
