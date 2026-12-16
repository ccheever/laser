import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.env.S+'/suite.wasm')));
const base = w.memory.grow(1) * 65536;
const result = new Uint32Array(w.memory.buffer, base, 1);
result[0]=0xffffffff;
assert.equal(w.laser_run_vectors(base),0);
assert.equal(result[0],0);

// Cursor equality occurs for dense projections. Reject invalid cursors,
// indices and word counts before modifying the row or the returned extent.
const mem=new Uint32Array(w.memory.buffer,base,80);
mem.set([base+64,1,base+160,10]);
mem[46]=0x3f800000;
const project=(start,slot)=>w.laser_st_project_pose(base,start,slot,7,1,0,base+8,base+24);
assert.equal(project(0,0),0);
assert.equal(mem[6],1);
assert.deepEqual([...mem.slice(16,18)],[1,7]);
for(const [start,slot,len] of [[1,0,10],[0,1,10],[0,0,9],[0,0,11]]) {
  mem[3]=len;
  mem[6]=42;
  mem[16]=99;
  assert.equal(project(start,slot),4);
  assert.equal(mem[16],99);
  assert.equal(mem[6],42);
}
