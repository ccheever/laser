import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const ptr=e.__heap_base.value;
e.memory.grow(1);
const tests=Object.keys(e).filter(n=>n.startsWith("laser_test_"));
assert(tests.length);
for(const name of tests){
  new DataView(e.memory.buffer).setUint32(ptr,0xffffffff,true);
  assert.equal(e[name](ptr),0,name);
  const view=new DataView(e.memory.buffer);
  if(/_roots_|_box_|_answers_/.test(name)) assert.equal(view.getUint32(ptr,true),0,name);
  else assert.equal(view.getUint8(ptr),1,name);
}
console.log(tests.length+" Wasm checks passed");
