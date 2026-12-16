// Exercise the same events against the joined Wasm ABI with exact slice lengths.
const fs = require('node:fs'), assert = require('node:assert/strict');
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const call = w['laser_'+process.argv[4]];
const p = w.memory.grow(1)*65536;
const mem = Buffer.from(w.memory.buffer);
let count=0, end=0;
for(const line of fs.readFileSync(process.argv[3],'utf8').trimEnd().split('\n')){
  const [kind,text]=line.split(' ');
  if(kind==='start'){
    const row=text.split(',').map(BigInt);
    mem.writeUInt32LE(p+16,p);
    mem.writeUInt32LE(row.length,p+4);
    row.forEach((x,i)=>mem.writeBigUInt64LE(x,p+16+i*8));
    end=p+16+row.length*8;
    mem[end]=0x45;
  } else {
    assert.equal(kind,'step');
    const [status,code,op,args,value]=text.slice(0,-1).split('|');
    if(value!==undefined) mem.writeBigUInt64LE(BigInt(value),p+16+8*17);
    assert.equal(call(p,+status,+code,p+8),0);
    assert.equal(mem.readUInt32LE(p+8),+op);
    assert.equal(mem.readBigUInt64LE(p+16),BigInt(op));
    for(const pair of args?args.split(','):[]){
      const [i,v]=pair.split('=');
      assert.equal(mem.readBigUInt64LE(p+16+8*(+i)),BigInt(v));
    }
    assert.equal(mem[end],0x45);
    count++;
  }
}
console.log(count);
