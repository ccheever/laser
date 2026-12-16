import fs from 'node:fs';
import assert from 'node:assert/strict';
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('view.wasm')));
const base = k.__heap_base.value;
k.memory.grow(32);
let count=0;
for(const line of fs.readFileSync('tuples.jsonl','utf8').trim().split('\n')){
  const [s,axes,expected]=JSON.parse(line);
  const mem=new DataView(k.memory.buffer);
  let at=base+40;
  const loan=(offset,bytes)=>{
    const slot=base+offset;
    mem.setUint32(slot,at,true);
    mem.setUint32(slot+4,bytes.length,true);
    new Uint8Array(k.memory.buffer,at,bytes.length).set(bytes);
    at+=bytes.length;
    return slot;
  };
  const src=loan(0,s);
  const modes=loan(8,axes);
  const want=typeof expected==='number'?null:Buffer.from(expected);
  const out=at;
  const dst=loan(16,new Uint8Array(want?.length??128));
  function run(){
    assert.equal(k.laser_cli_fv_tuples(src,modes,dst,base+24),0);
    return Number(new DataView(k.memory.buffer).getBigInt64(base+24,true));
  }
  assert.equal(run(),want?.length??expected);
  if(want){
    assert.deepEqual(Buffer.from(k.memory.buffer,out,want.length),want);
    const split=want.indexOf(',"light":');
    const caps=[0,1,want.length-1];
    if(split>=0)caps.push(split,split+9,split+10);
    for(const cap of caps){
      new DataView(k.memory.buffer).setUint32(dst+4,cap,true);
      assert.equal(run(),-1);
    }
  }
  count++;
}
console.log(count);
