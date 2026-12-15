import {readFileSync as read} from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:w}}=await WebAssembly.instantiate(read("motion.wasm"));
const base=w.memory.grow(1)*65536;
const val=new Uint32Array(w.memory.buffer,base);
const data=read("sample.bin");
const u=new Uint32Array(data.buffer,data.byteOffset,data.length/4);
const f=new Float32Array(data.buffer,data.byteOffset,data.length/4);
const result=new Float32Array(w.memory.buffer,base);
for(let i=0;i<u.length;i+=16){
    assert.equal(w.laser_gc_sampling_exact_track_fraction(u[i],u[i+1],f[i+2],u[i+3],u[i+4],u[i+5],u[i+6],u[i+7],u[i+8],base),0);
    assert.equal(val[0],u[i+13]);
    const frac=result[0];
    assert.equal(w.laser_gc_sampling_exact_track_f32(f[i+9],f[i+10],frac,u[i+7],base),0);
    assert.equal(val[0],u[i+14]);
    assert.equal(w.laser_gc_sampling_exact_track_colour(u[i+11],u[i+12],frac,u[i+7],base),0);
    assert.equal(val[0],u[i+15]);
}
console.log(u.length/16,"Wasm samples");
