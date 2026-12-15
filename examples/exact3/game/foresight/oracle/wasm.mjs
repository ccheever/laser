import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const { exports: w } = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.env.S+'/suite.wasm')));
const base = w.memory.grow(1) * 65536;
const result = new Uint32Array(w.memory.buffer, base, 1);
result[0]=0xffffffff;
assert.equal(w.laser_run_vectors(base),0);
assert.equal(result[0],0);

// Exercise the production ABI with buffers that cannot fit in a K stack
// frame or a Pilot test. The output slice is disjoint from both inputs.
import {inflateSync} from 'node:zlib';
const start = w.memory.grow(140)*65536;
const mem = new Uint8Array(w.memory.buffer);
const words = new Uint32Array(w.memory.buffer, start, 32);
const pack = (i,p,n) => { words[i]=p; words[i+1]=n; return start+4*i; };
const pixels=start+128, save=pixels+65536, dst=save+4194304;
const reply=start+32, max=4194304;
const size=()=>Number(new DataView(w.memory.buffer).getBigUint64(reply+8,true));
const encode=(n,cap)=> {
  assert.equal(w.laser_fs_encode_playable_png(128,128,pack(0,pixels,65536),
    pack(2,save,n),0n,0n,0n,pack(4,dst,cap),reply),0);
  return words[8];
};
assert.equal(encode(max-33,0),7);
assert.equal(size(),max+1);
assert.equal(encode(max-34,0),9);
mem.set([137,80,78,71,13,10,26,10],pixels);
assert.equal(w.laser_fs_scan(pack(0,pixels,8),pack(2,save,max-33),pack(4,dst,0),
    1,0,0n,0n,0n,reply),0);
assert.equal(words[8],7);
for(let i=0;i<65536;i++) mem[pixels+i]=(i*7+3)&255;
assert.equal(encode(0,0),9);
const cap=size();
assert.equal(encode(0,cap),0);
const png=Buffer.from(mem.slice(dst,dst+size()));
const id=png.indexOf('IDAT');
assert.ok(id>4);
const raw=inflateSync(png.subarray(id+4,id+4+png.readUInt32BE(id-4)));
assert.equal(raw.length,128*513);
for(let row=0;row<128;row++) {
  assert.equal(raw[row*513],0);
  const p=pixels+row*512;
  assert.deepEqual(raw.subarray(row*513+1,(row+1)*513),Buffer.from(mem.slice(p,p+512)));
}
