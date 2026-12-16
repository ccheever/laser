import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.env.S+'/suite.wasm')));
const base = w.memory.grow(1) * 65536;
const result = new Uint32Array(w.memory.buffer, base, 1);
result[0]=0xffffffff;
assert.equal(w.laser_run_vectors(base),0);
assert.equal(result[0],0);

// The bad slot must fail the exported precondition, before a row is read.
const mem=new Uint32Array(w.memory.buffer,base,80);
mem.set([base+64,1,base+128,1]);
const update=slot=>w.laser_co_update(base,slot,7,1,1,1,0,0,0,base+32);
assert.equal(update(0),0);
assert.deepEqual([...mem.slice(16,18)],[1,7]);
mem[8]=42;
assert.equal(update(1),4);
assert.equal(mem[8],42);
assert.deepEqual([...mem.slice(16,18)],[1,7]);
assert.equal(w.laser_co_observe(base,1,1n,base+32),4);
assert.equal(w.laser_co_overlap_step(3n,2n,0n,0n,0,base+32),4);
mem[1]=0;
assert.equal(w.laser_co_compare_grid(base,base+8,0,0,0,base+32),4);
assert.equal(w.laser_co_compare_grid(base+8,base,0,0,0,base+32),4);
