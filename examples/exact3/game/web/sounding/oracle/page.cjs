const fs=require('fs'), assert=require('assert');
const [file,reference]=process.argv.slice(2);
const w=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports;
const p=Number(w.__heap_base.value);
w.memory.grow(1);
// The wasm32 ABI passes the mutable slice descriptor by address.
const b=new DataView(w.memory.buffer), length=p+16;
b.setUint32(p,p+32,true);
b.setUint32(p+4,4096,true);
assert.strictEqual(w.laser_sounding_schema(p,length),0);
const n=new DataView(w.memory.buffer).getUint32(length,true);
assert.deepStrictEqual(Buffer.from(w.memory.buffer,p+32,n),fs.readFileSync(reference));
