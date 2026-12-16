import fs from 'node:fs';
import assert from 'node:assert/strict';
const module = new WebAssembly.Module(fs.readFileSync('view.wasm'));
const {exports: k} = new WebAssembly.Instance(module);
const base = k.__heap_base.value;
k.memory.grow(32);
const mem = new DataView(k.memory.buffer);
const bytes = new Uint8Array(k.memory.buffer);
function loan(a,p,n){
  mem.setUint32(a,p,true);
  mem.setUint32(a+4,n,true);
  return a;
}
let count=0;
for (const line of fs.readFileSync('rows.jsonl','utf8').trim().split('\n')){
  const [op,arg,s,want]=JSON.parse(line);
  const input=Buffer.from(op==='temp'?arg:s);
  const name=base+32;
  bytes.set(input,name);
  const src=loan(base,name,input.length);
  const ret=base+16;
  if(op==='temp'){
    assert.equal(k.laser_cli_fv_temp_name(src,ret),0);
    assert.equal(mem.getUint8(ret),Number(s));
  }else{
    const output=name+input.length+8;
    if(typeof want==='number'){
      const dst=loan(base+8,output,512);
      assert.equal(k.laser_cli_fv_icon_query(op,BigInt(arg),src,dst,ret),0);
      assert.equal(mem.getBigInt64(ret,true),BigInt(want),line);
      count++;
      continue;
    }
    const expected=Buffer.from(want);
    const dst=loan(base+8,output,expected.length);
    const param=BigInt(line.split(',')[1]);
    assert.equal(k.laser_cli_fv_icon_query(op,param,src,dst,ret),0);
    assert.equal(mem.getBigInt64(ret,true),BigInt(expected.length));
    assert.deepEqual(bytes.slice(output,output+expected.length),new Uint8Array(expected));
    for(const cap of new Set([0,1,Math.min(32,expected.length-1),expected.length-1])){
    if(cap>=expected.length)continue;
    loan(base+8,output,cap);
    assert.equal(k.laser_cli_fv_icon_query(op,param,src,dst,ret),0);
    assert.equal(mem.getBigInt64(ret,true),-1n,line); }
  }
  count++;
}
console.log(count);
