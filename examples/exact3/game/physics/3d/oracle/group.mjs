import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const [wasm,file,entry]=process.argv.slice(2);
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync(wasm));
const fn=w["laser_"+entry];
assert.equal(typeof fn,"function");
const rows=readFileSync(file,"utf8").trimEnd().split("\n");
const bytes=Math.max(...rows.map(row=>row.length/2));
const start=w.memory.grow(Math.ceil((16+bytes)/65536))*65536;
const args=new Uint32Array(w.memory.buffer,start,3);
for (const [i,row] of rows.entries()) {
    const [tag,hex]=row.split(" ");
    const data=Buffer.from(hex,"hex");
    new Uint8Array(w.memory.buffer,start+16,data.length).set(data);
    args.set([start+16,data.length,0xffffffff]);
    assert.equal(fn(start,start+8),0,tag+" trap "+i);
    assert.equal(args[2],0,tag+" result "+i);
}
console.log(rows.length);
