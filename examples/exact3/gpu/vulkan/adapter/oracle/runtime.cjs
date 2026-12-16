// Replay the original host trace through the joined Wasm export.
const fs = require('node:fs'), assert = require('node:assert/strict');
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = w.memory.grow(1) * 65536;
const mem = Buffer.from(w.memory.buffer);
const state=p+64, ids=p+256, detail=p+512, out=p+1024;
function descriptor(n, ptr, len) {
  mem.writeUInt32LE(ptr,p+n);
  mem.writeUInt32LE(len,p+n+4);
}
function fields(text) {
  return text ? text.split(',').map(item=>item.split('=').map(BigInt)) : [];
}
descriptor(0,state,15);
descriptor(24,out,128);
let count=0;
for (const line of fs.readFileSync(process.argv[3],'utf8').trimEnd().split('\n')) {
  const [kind,text]=line.split(' ');
  if (kind==='start') {
    mem.fill(0,state,state+120);
    mem.fill(0xa5,out,out+129);
    for (const [i,v] of fields(text)) mem.writeBigUInt64LE(v,state+8*Number(i));
  } else if (kind==='step') {
    const [bad,code,value,list,hex,op,args]=text.split('|');
    const devices=list ? list.split(',').map(BigInt) : [];
    devices.forEach((v,i)=>mem.writeBigUInt64LE(v,ids+8*i));
    const bytes=Buffer.from(hex,'hex');
    bytes.copy(mem,detail);
    descriptor(8,ids,devices.length);
    descriptor(16,detail,bytes.length);
    assert.equal(w.laser_gv_runtime(p,+bad,+code,BigInt(value),p+8,p+16,p+24,p+32),0);
    assert.equal(mem.readUInt32LE(p+32),+op);
    assert.equal(mem.readBigUInt64LE(state),BigInt(op));
    for (const [i,v] of fields(args)) assert.equal(mem.readBigUInt64LE(state+8*Number(i)),v);
    count++;
  } else {
    assert.equal(kind,'end');
    const answer=Buffer.from(text.slice(0,-1),'hex');
    assert.equal(mem.readBigUInt64LE(state+96),BigInt(answer.length));
    assert.deepEqual(mem.subarray(out,out+answer.length),answer);
    assert.equal(mem[out+answer.length],0xa5);
  }
}
console.log(count);
