// Probe entry contracts separately from K's internal bounds checks.
// The slots are fields of the shared P3MeshView in declaration order.
import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const p=w.memory.grow(1)*65536;
const words=p+128;
const view=new Uint32Array(w.memory.buffer,p,12);
const take=(start,length,tri=0)=>{
    view.set([0,start,length,3,1,1,1,29,36,41,words,57]);
    return w.laser_p3_mesh_resident(p,p+40,tri,6,p+48,p+60,p+72);
};
new Uint32Array(w.memory.buffer,words,4).set([3,1,1,1]);
assert.equal(take(0,57),0);
assert.equal(new Uint8Array(w.memory.buffer,p+72,1)[0],1);
assert.equal(take(58,1),4);
assert.equal(take(1,57),4);
assert.equal(take(0,57,1),4);
assert.equal(take(0,0),4,"zero length must fail the contract");
console.log("Resident ABI controls passed");
