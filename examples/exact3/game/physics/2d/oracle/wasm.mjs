import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {exports:w}=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.env.S+'/suite.wasm')));
const address=w.memory.grow(1)*65536;
const slot = () => new Uint32Array(w.memory.buffer,address,3);
slot().set([0xaaaaaaaa,0xffffffff,0xbbbbbbbb]);
assert.equal(w.laser_p2_replay(address+4),0);
// The solver arenas can grow memory and detach the old ArrayBuffer.
const result=slot();
assert.equal(result[1],0);
assert.equal(result[0],0xaaaaaaaa);
assert.equal(result[2],0xbbbbbbbb);
