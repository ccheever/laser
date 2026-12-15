const fs = require('fs');
const assert = require('assert');
const m = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const a = new WebAssembly.Instance(m,{}).exports;
a.memory.grow(2);
const p = Number(a.__heap_base.value);
const data=new Uint8Array(a.memory.buffer);
let count=0;
for(const name of Object.keys(a).filter(k=>k.startsWith("laser_test_"))){
    data[p]=0;
    assert.equal(a[name](p),0,name);
    assert.equal(data[p],1,name);
    count++;
}
assert(count);
console.log(count);
