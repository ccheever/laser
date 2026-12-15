import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const ptr=e.__heap_base.value;
e.memory.grow(1);
const tests=Object.keys(e).filter(n=>n.startsWith("laser_test_"));
assert(tests.length);
for(const name of tests){
  const a=new Uint8Array(e.memory.buffer);
  a[ptr]=0;
  assert.equal(e[name](ptr),0,name);
  assert.equal(new Uint8Array(e.memory.buffer)[ptr],1,name);
}
console.log(tests.length+" Wasm checks passed");
