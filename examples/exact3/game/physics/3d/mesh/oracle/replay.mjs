import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync(process.argv[4]));
const rows=readFileSync(process.argv[2],"utf8").trimEnd().split("\n");
const base=w.memory.grow(12)*65536;
const mem=new Uint32Array(w.memory.buffer,base);
const features=readFileSync(process.argv[3],"utf8").trimEnd().split("\n");
let count=0;
let faces=0;
for (const [i,row] of rows.entries()) {
    const [tag,nv,nt,status,...hex]=row.split(" ");
    const words=hex.map(x=>parseInt(x,16));
    const n=+nv,t=+nt;
    const ns=2+3*(n+t), len=12+4*n+33*t;
    const src=8,out=src+ns,tmp=out+len;
    const addr=k=>base+k*4;
    assert.ok(tmp+6*t<=mem.length);
    mem.fill(0xdeadbeef,0,tmp+6*t);
    mem.set([addr(src),ns,addr(out),len,addr(tmp),6*t,0xffffffff]);
    mem.set([n,t],src);
    mem.set(words.slice(0,ns-2),src+2);
    const where=tag+" #"+(i+1)+" ("+n+","+t+")";
    assert.equal(w.laser_p3_mesh_seal(base,base+8,base+16,base+24),0,where+" trap");
    assert.equal(mem[6],+status,where+" status");
    if (+status!==0) continue;
    mem.set([addr(tmp),t,0xffffffff],4);
    assert.equal(w.laser_p3_mesh_clusters(base+8,base+16,base+24),0,where+" clusters");
    assert.equal(mem[6],0);
    const expected=words.slice(ns-2);
    assert.equal(expected.length,len+t);
    for (let k=0;k<expected.length;k++) {
        if (mem[out+k]!==expected[k]) {
            throw Error(where+" word "+k+" want "+expected[k].toString(16)+" got "+mem[out+k].toString(16));
        }
    }
    const probe=features[count].split(" ").slice(1).map(x=>parseInt(x,16));
    assert.ok(probe.length>=32);
    mem.set(probe,tmp+t);
    mem.set([addr(tmp+t),4*probe.length,0xffffffff],6);
    assert.equal(w.laser_p3_check_feature(base+8,base+16,base+24,base+32),0,where+" feature trap");
    assert.equal(mem[8],0,where+" feature");
    count++;
    faces+=t;
}
assert.equal(count,features.length);
console.log(JSON.stringify({tables:rows.length,sealed:count,rejected:rows.length-count,faces}));
// FFI transport failures at the exact word boundaries use no table fixture.
const input=[3,1,0,0,0,0x3f800000,0,0,0,0x3f800000,0,0,1,2];
for (const [ns,len,work,status] of [[0,57,6,7],[1,57,6,7],[2,57,6,7],[13,57,6,7],
        [14,56,6,8],[14,57,5,8],[14,57,6,0]]) {
    mem.fill(0xdeadbeef,0,120);
    mem.set([base+32,ns,base+96,len,base+336,work,0xffffffff]);
    mem.set(input,8);
    assert.equal(w.laser_p3_mesh_seal(base,base+8,base+16,base+24),0);
    assert.equal(mem[6],status);
    if (status===0) {
        mem[5]=0;
        assert.equal(w.laser_p3_mesh_clusters(base+8,base+16,base+24),0);
        assert.equal(mem[6],8);
    }
}
// Empty topology precedes the length check.
mem.set([base+32,2,base+96,57,base+336,6,0xffffffff]);
mem.set([0,0],8);
assert.equal(w.laser_p3_mesh_seal(base,base+8,base+16,base+24),0);
assert.equal(mem[6],1);
// An oversized dirty workspace leaves a gap between the merge buffers.
mem.fill(0xdeadbeef,0,128);
mem.set([base+32,14,base+96,57,base+336,9,0xffffffff]);
mem.set(input,8);
assert.equal(w.laser_p3_mesh_seal(base,base+8,base+16,base+24),0);
assert.equal(mem[6],0);
const codec=readFileSync(process.argv[5],"utf8").trimEnd().split("\n");
for (const [i,row] of codec.entries()) {
    const bytes=Buffer.from(row,"hex");
    mem.set([base+32,bytes.length,i===0?1:0,0xffffffff]);
    new Uint8Array(w.memory.buffer,base+32,bytes.length).set(bytes);
    assert.equal(w.laser_p3_check_codec(base,i===0?1:0,base+12),0,"codec trap "+i);
    assert.equal(mem[3],0,"codec comparison "+i);
}
