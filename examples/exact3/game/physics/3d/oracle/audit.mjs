import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("audit.wasm"));
const base=w.memory.grow(1)*65536;
const mem=new Uint32Array(w.memory.buffer,base);
const rows=readFileSync(process.argv[2],"utf8").trim().split("\n");
const names=[...new Set(rows.map(row=>row.split(" ")[0]))].sort();
for (const [n,line] of rows.entries()) {
    const [name,...data]=line.split(" ");
    mem.set([base+16,data.length*4,0xffffffff,0]);
    mem.set(data.map(x=>parseInt(x,16)),4);
    assert.equal(w.laser_p3_audit(names.indexOf(name),base,base+8),0);
    assert.equal(mem[2],0,`vector ${n+1} ${name}`);
}
console.log(rows.length,"vectors");
mem.set([base+16,0,0xffffffff,0]);
assert.equal(w.laser_p3_audit(names.length,base,base+8),0);
assert.equal(mem[2],0,"private rotation checks");
