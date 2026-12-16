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
assert.equal(png.readUInt16LE(id+7),65535);
const raw=inflateSync(png.subarray(id+4,id+4+png.readUInt32BE(id-4)));
assert.equal(raw.length,128*513);
for(let row=0;row<128;row++) {
  assert.equal(raw[row*513],0);
  const p=pixels+row*512;
  assert.deepEqual(raw.subarray(row*513+1,(row+1)*513),Buffer.from(mem.slice(p,p+512)));
}

// Construct independent, CRC-valid chunks on each side of the decode limit.
// A bad CRC would bail out before the envelope size comparison.
import {crc32} from 'node:zlib';
for (const n of [max, max+1]) {
  const chunk=Buffer.alloc(n+20);
  chunk.set([137,80,78,71,13,10,26,10]);
  chunk.writeUInt32BE(n,8);
  chunk.write('exAcEX3M',12,'ascii');
  chunk.writeUInt16BE(1,20);
  chunk.writeUInt32BE(n-34,46);
  chunk.writeUInt32BE(crc32(chunk.subarray(12,n+16)),n+16);
  mem.set(chunk,dst);
  assert.equal(w.laser_fs_scan(pack(0,dst,chunk.length),pack(2,save,0),pack(4,pixels,0),
    0,0,0n,0n,0n,reply),0);
  assert.equal(words[8],n===max ? 0 : 7);
  assert.equal(size(),n===max ? n-34 : n);
}

// Call the streaming prefix directly, independent of the preflight check.
// A size request and a refusal have different codes and length payloads.
for (const n of [max-35, max-34, max-33]) {
  assert.equal(w.laser_fs_prefix(128,128,pack(2,save,n),0n,0n,0n,1,pack(4,dst,0),reply),0);
  assert.equal(words[8],n>max-34 ? 7 : 9);
  assert.equal(size(),n+(n>max-34 ? 34 : 89));
}

// Test requires at the exported boundary. Invalid loans must be rejected
// before the ring touches either the backing slot or the result record.
const ring=pack(0,pixels,1);
for (const [head,count,capacity] of [[0,0,0n],[1,0,1n],[0,2,2n]]) {
  words.fill(0x55,8,11);
  mem.fill(0x33,pixels,pixels+8);
  assert.equal(w.laser_fs_ring_write(ring,head,count,capacity,47n,reply),4);
  assert.deepEqual([...words.slice(8,11)],[0x55,0x55,0x55]);
  assert.ok(mem.slice(pixels,pixels+8).every(x=>x===0x33));
}
assert.equal(w.laser_fs_ring_write(ring,0,0,1n,47n,reply),0);
assert.deepEqual([...words.slice(8,11)],[0,0,1]);
assert.equal(w.laser_fs_ring_find(ring,2,47n,reply),4);
assert.equal(w.laser_fs_ring_find(ring,0,47n,reply),0);
assert.deepEqual([...words.slice(8,10)],[3,0]);
