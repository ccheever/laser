import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
const [wasm,file,entry]=process.argv.slice(2);
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync(wasm));
const rows=readFileSync(file,"utf8").trimEnd().split("\n");
const bytes=Math.max(...rows.map(row=>row.length/2));
const base=w.memory.grow(Math.ceil((24+bytes)/65536))*65536;
for(const [i,row] of rows.entries()){
    const [tag,hex]=row.split(" ");
    const raw=Buffer.from(hex,"hex");
    const words=raw.readUInt32LE();
    new Uint8Array(w.memory.buffer,base+24,raw.length).set(raw);
    const data=base+28+4*words;
    new Uint32Array(w.memory.buffer,base,5).set([base+28,words,data,raw.length-4-4*words,0xffffffff]);
    assert.equal(w["laser_"+entry](base,base+8,base+16),0,tag+" trap "+i);
    assert.equal(new Uint32Array(w.memory.buffer,base+16,1)[0],0,tag+" check "+i);
}
console.log(rows.length);
