const fs=require('fs'), assert=require('assert');
const [path,name]=process.argv.slice(2);
const w=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path))).exports;
const p=Number(w.__heap_base.value);
w.memory.grow(1);
const b=new DataView(w.memory.buffer);
if(name==="sky"){
  assert.strictEqual(w.laser_sky_until(7,p),0);
  assert.strictEqual(b.getBigUint64(p,true),0xffffffffffffffffn);
} else if(name==="guide"){
  assert.strictEqual(w.laser_guide_shift(2.5,4,p),0);
  assert.strictEqual(b.getFloat32(p,true),6.5);
} else {
  assert.strictEqual(w.laser_sounding_sample(479,p),0);
  assert.strictEqual(b.getUint32(p,true),((479*37%64-32)*20)&65535);
}
console.log(name+" one native-ABI call in WebAssembly passed");
