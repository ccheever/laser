import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("suite.wasm"));
const address=w.memory.grow(1)*65536;
const result=new Uint32Array(w.memory.buffer,address,1);
result[0]=0xffffffff;
assert.equal(w.laser_p3_replay(address),0);
assert.equal(result[0],0);
