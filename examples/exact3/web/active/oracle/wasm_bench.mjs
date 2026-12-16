import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {hrtime} from 'node:process';

const rows=readFileSync('oracle/parse.tsv','utf8').trimEnd().split('\n')
  .map(line=>line.split(':').map(h=>h==='-'?null:Buffer.from(h,'hex')));
async function reader(path) {
  const module=await WebAssembly.compile(readFileSync(path));
  assert.deepEqual(WebAssembly.Module.imports(module),[]);
  const {exports:r}=await WebAssembly.instantiate(module);
  const initialMemory=r.memory.buffer.byteLength;
  function batch(count,check=false) {
    let sum=0;
    const start=hrtime.bigint();
    for(let j=0;j<count;j++) for(const [text,expected] of rows) {
      const base=r.prepare(text.length);
      assert(base);
      new Uint8Array(r.memory.buffer,base,text.length).set(text);
      const ptr=r.parse(),len=r.size();
      if(check) {
        if(expected===null) {assert(!ptr); assert.equal(len,0);}
        else {
          assert(ptr);
          assert.deepEqual(Buffer.from(r.memory.buffer,ptr,len),expected);
        }
      }
      sum+=len+(ptr?1:0);
      if(len) sum+=new Uint8Array(r.memory.buffer,ptr,len)[len-1];
    }
    return [Number(hrtime.bigint()-start),sum];
  }
  batch(1,true);
  batch(4);
  return {batch,initialMemory,bytes:readFileSync(path).length,memory:r.memory.buffer.byteLength};
}

const rust=await reader(process.argv[2]), k=await reader(process.argv[3]);
const samples=[];
for(let i=0;i<11;i++) {
  const first=i%2?k:rust, second=i%2?rust:k;
  const a=first.batch(4), b=second.batch(4), control=rust.batch(4);
  assert.equal(a[1],b[1]);
  assert.equal(a[1],control[1]);
  samples.push([i%2?b[0]:a[0],i%2?a[0]:b[0],control[0],a[1]]);
}
const sorted=samples.map(([r,k])=>k-r).sort((a,b)=>a-b);
console.log(JSON.stringify({workload:'reader prepare + parse + size, four passes',casesPerPass:rows.length,
  columns:['rust_ns','k_ns','rust_control_ns','checksum'],rust,k,samples,
  medianDifference:sorted[5],interval:[sorted[1],sorted[9]],node:process.version}));
