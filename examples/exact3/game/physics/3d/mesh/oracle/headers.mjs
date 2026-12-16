import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("fault.wasm"));
const ptr=w.memory.grow(2)*65536;
let sealed=0;
for(const line of readFileSync(process.argv[2],"utf8").trim().split("\n")){
    const [tag,n,t,status,...hex]=line.split(" ");
    if (+status!==0) continue;
    const start=3*(+n + +t);
    const store=hex.slice(start,hex.length-(+t)).map(x=>parseInt(x,16));
    const buf=new Uint32Array(w.memory.buffer,ptr,3+store.length);
    buf.set([ptr+12,store.length,0xffffffff,...store]);
    assert.equal(w.laser_p3_mt_header(ptr,ptr+8),0,tag);
    assert.equal(new Uint32Array(w.memory.buffer,ptr+8,1)[0],0,tag);
    sealed++;
}
assert.ok(sealed);
