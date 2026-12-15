import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("suite.wasm"));
const addr=w.memory.grow(1)*65536;
for (const [name,limit] of [["columns",32],["mode",3],["slot",1]]) {
    const fn=w["laser_p3_guard_"+name];
    assert.equal(fn(limit-1,addr),0,name+" last legal input");
    const result=new Uint32Array(w.memory.buffer,addr,1);
    result[0]=0xffffffff;
    assert.equal(fn(limit,addr),4,name+" requires refusal");
    assert.equal(result[0],0xffffffff,name+" no output on refusal");
}
