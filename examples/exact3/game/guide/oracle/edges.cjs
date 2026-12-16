// Exact lengths accepted by the Rust API, including the largest u16 count.
const assert=require("node:assert/strict");
const wasm=new WebAssembly.Module(require("node:fs").readFileSync(process.argv[2]));
const w=new WebAssembly.Instance(wasm).exports;
w.memory.grow(16);
const p=Number(w.__heap_base.value)+32, q=p+800000, r=q+256;
const mem=new DataView(w.memory.buffer);
function slice(a,n){
  const desc=a===p?p-16:q-16;
  mem.setUint32(desc,a,true);
  mem.setUint32(desc+4,n,true);
  return desc;
}
const bytes=(a,n)=>Buffer.from(w.memory.buffer,a,n).toString("utf8");
assert.equal(w.laser_guide_layout(slice(p,9),slice(q,2),r),0);
assert.equal(bytes(p,9),"READY\nSET");
assert.equal(w.laser_guide_level(slice(p,14),r),0);
assert.equal(bytes(p,14),"....\n.==.\n####");
assert.equal(w.laser_guide_spawn(slice(p,65535),r),0);
assert.equal(mem.getFloat32(p+12*65534+4,true),Math.fround(Math.fround(8191*Math.fround(0.2))+0.5));
new Uint8Array(w.memory.buffer,p,32).fill(65);
assert.equal(w.laser_guide_diagnostic(63,slice(p,32),slice(q,96),r),0);
assert.equal(bytes(q,mem.getUint32(r,true)),"guide example '"+"A".repeat(32)+"' differs from its compiled source");
