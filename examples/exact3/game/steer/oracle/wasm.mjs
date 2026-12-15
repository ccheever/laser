import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.env.S+'/suite.wasm')));
const base = w.memory.grow(1) * 65536;
const result = new Uint32Array(w.memory.buffer, base, 1);
result[0]=0xffffffff;
assert.equal(w.laser_run_vectors(base),0);
assert.equal(result[0],0);
