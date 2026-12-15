import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const [binary,inputs]=process.argv.slice(2);
const {instance:{exports:api}}=await WebAssembly.instantiate(readFileSync(binary));
const packets=readFileSync(inputs);
const base=Number(api.__heap_base.value);
api.memory.grow(1+Math.ceil(packets.length/65536));
const view=new DataView(api.memory.buffer);
new Uint8Array(view.buffer,base+64,packets.length).set(packets);
assert.equal(api.laser_lb_flow_contract(base+8),0);
assert.equal(view.getUint8(base+8),1);
let passed=0;
for(let pos=0;pos<packets.length;){
    const n=packets.readUInt32LE(pos);
    view.setUint32(base,base+64+pos+4,true);
    view.setUint32(base+4,n,true);
    assert.equal(api.laser_lb_flow_check(base,base+8),0,"trap at "+pos);
    assert.equal(view.getUint8(base+8),1,"mismatch at "+pos);
    pos+=4+n;
    passed++;
}
assert(passed);
console.log(passed);
