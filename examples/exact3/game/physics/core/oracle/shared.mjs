import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {exports:w}=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2])));
const address=w.memory.grow(1)*65536;
new Uint32Array(w.memory.buffer,address,1)[0]=0xffffffff;
assert.equal(w.laser_pc_shared_test(address),0);
// A growing arena may have detached the original memory buffer.
assert.equal(new Uint32Array(w.memory.buffer,address,1)[0],0);
