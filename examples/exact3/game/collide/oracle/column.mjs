import fs from 'node:fs';
import assert from 'node:assert/strict';
const {exports:w}=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])));
// Offset zero of the new page holds four ptr/len descriptors. The row
// stride and offsets below are independent of the generated bindings.
const b=w.memory.grow(1)*65536;
const buf=w.memory.buffer, header=new Uint32Array(buf,b,8), ret=new Uint8Array(buf,b+48,1);
const base=b+128, gens=base+512*48, bits=gens+2048, dst=bits+64;
header.set([base,512,gens,512,bits,8,dst,10]);
const gen=new Uint32Array(buf,gens,512), mask=new BigUint64Array(buf,bits,8), rows=new Uint32Array(buf,base,512*12), out=new Uint32Array(buf,dst,10);
const first=0xfffffe00;
let seed=80773436;
function next(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed}
let checked=0,pairs=0; const branches=new Set();
for (let j=0;j<8;j++) mask[j]=(BigInt(next())<<32n)|BigInt(next());
for (let i=0;i<512;i++){
 gen[i]=next();
 const masks=[0,0xffffffff,1<<(i&31),0x80000000,next(),next()&0x55555555];
 // Poison inactive dimension fields to catch reads through the wrong tag.
 rows.set([i%3,next(),next(),next(),next(),next(),next(),next(),next(),masks[i%6],masks[(i>>2)%6],(i>>1)&1],12*i);
}
for (let i=0;i<512;i++){
 const a=rows.subarray(12*i,12*i+12);
 const dims=a[0]==2?[a[3],a[4],a[5]]:[a[1],a[0]?a[2]:0,0];
 const expected=[a[0],...dims,...a.subarray(6)];
 for(const stale of [0,1]){
   const id=(BigInt((gen[i]^stale)>>>0)<<32n)|BigInt(first+i);
   const want=!stale && Boolean((mask[i>>6]>>BigInt(i&63))&1n);
   out.fill(0xcccccccc);ret[0]=2;
   assert.equal(w.laser_co_collider_read(b,b+8,b+16,first,id,b+24,b+48),0);
   assert.equal(ret[0],Number(want));
   assert.deepEqual([...out],want?expected:Array(10).fill(0xcccccccc));
   checked++;
 }
 for(let j=0;j<512;j++){
   const c=rows.subarray(j*12,j*12+12);
   const x=(a[9]&c[10])!==0,y=(c[9]&a[10])!==0;
   branches.add([x,y,a[11],c[11]].join());
   for(const [fn,want] of [[w.laser_co_collider_allows,x&&y],[w.laser_co_collider_trigger,Boolean(a[11]||c[11])&&(x||y)]]){
     ret[0]=2;
     assert.equal(fn(base+i*48,base+j*48,b+48),0);
     assert.equal(ret[0],Number(want));
     pairs++;
   }
 }
}
// Every combination of the two overlaps and both sensors was visited.
assert.equal(branches.size,16);
console.log({checked,pairs,branches:branches.size});
