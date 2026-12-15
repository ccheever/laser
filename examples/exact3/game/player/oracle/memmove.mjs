import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
assert.ok(process.argv.length>2, 'provide at least one Wasm module');
for(const file of process.argv.slice(2)) {
 const mod=new WebAssembly.Module(readFileSync(file));
 assert.deepEqual(WebAssembly.Module.imports(mod),[]);
 const {memory,memmove}=new WebAssembly.Instance(mod).exports;
 const ptr=memory.grow(1)*65536;
 const a=new Uint8Array(memory.buffer,ptr,80);
 let n=0;
 for(let dst=0;dst<17;dst++)for(let src=0;src<17;src++)for(let count=0;count<=64;count++){
   a.set(Array.from({length:80},(_,i)=>i*3));
   const expected=a.slice().copyWithin(dst,src,src+count);
   assert.equal(memmove(ptr+dst,ptr+src,count),ptr+dst);
   assert.deepEqual(a,expected);
   n++;
 }
 console.log(file.split('/').pop(),n);
}
