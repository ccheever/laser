import fs from "node:fs";
import assert from "node:assert/strict";

const path = process.argv[2];
async function load(name) {
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(path+"/"+name+".wasm"));
  const w=instance.exports;
  const base=w.memory.grow(32)*65536;
  const bytes=Buffer.from(w.memory.buffer,base);
  function slice(offset,ptr,n) {
    bytes.writeUInt32LE(base+ptr,offset);
    bytes.writeUInt32LE(n,offset+4);
    return base+offset;
  }
  function call(fn,...args) {
    bytes.writeUInt32LE(0);
    assert.equal(w["laser_gp_"+fn](...args,base),0,fn);
    return bytes.readUInt32LE();
  }
  return {bytes,slice,call};
}
const {bytes,slice,call}=await load("post");
const counts={post:0,scale:0};
for (const line of fs.readFileSync("oracle/plans.txt","utf8").trim().split("\n")) {
  const [kind,...row]=line.split(" ");
  const a=row.map(Number);
  counts[kind]++;
  if (kind==="post") {
    const [count,mask,n]=a;
    const flags=[0,4,5,7,1,2,3,6].map(bit=>(mask>>bit)&1);
    for (let i=0;i<=n;i++) {
      assert.equal(call("schedule",count,i,...flags,slice(8,64,6)),Number(i<n));
      if(i<n) for(let j=0;j<6;j++) assert.equal(bytes.readUInt32LE(64+4*j),a[3+6*i+j]);
    }
  } else {
    const [width,height,pct,mask,w,h,n]=a;
    bytes.fill(0,64,72);
    const scaled=call("scaled",width,height,pct,mask&1,slice(8,64,2));
    assert.equal(bytes.readUInt32LE(64),w);
    assert.equal(bytes.readUInt32LE(68),h);
    for(let i=0;i<=n;i++) assert.equal(call("scale_order",i,scaled,mask>>1),i<n?a[7+i]:0);
  }
}
const frames=fs.readFileSync(path+"/example.bytes");
assert.equal(frames.readUInt32LE(),frames.length-4);
let count=0,p=4,written=0;
while(p<frames.length){
  const n=frames.readUInt32LE(p);
  bytes.writeUInt32LE(n,64+count*4);
  frames.copy(bytes,512+written,p+4,p+4+n);
  written+=n;
  count++;
  p+=4+n;
}
assert.equal(count,16);
const dst=512+written;
assert.equal(call("frames",slice(8,64,count),slice(16,512,written),slice(24,dst,frames.length)),frames.length);
assert.deepEqual(bytes.subarray(dst,dst+frames.length),frames);
counts.frames=count;
const stage=await load("stage");
const packets=fs.readFileSync(path+"/args.frames");
const source=packets.subarray(4,4+packets.readUInt32LE()).toString("latin1");
counts.stages=0;
for (const match of source.matchAll(/\n@fragment fn post_fragment_(\d+)\(/g)) {
  const number=Number(match[1]);
  const field=source.slice(match.index).match(/post_\d+_effect/)[0];
  const n=stage.call("numbered",1,parseInt(field.split("_")[1]),stage.slice(8,64,64));
  assert.equal(stage.bytes.subarray(64,64+n).toString(),field);
  const length=stage.call("stage",number,stage.slice(8,64,n),0,Number(number<9),stage.slice(16,256,4096));
  assert.ok(length>0);
  assert.equal(stage.bytes.subarray(256,256+length).toString("latin1"),source.slice(match.index,match.index+length));
  counts.stages++;
}
assert.equal(counts.stages,10);
console.log(JSON.stringify(counts));
