import fs from 'node:fs';
const {instance:{exports:e}}=await WebAssembly.instantiate(fs.readFileSync(process.argv[2]));
const at=e.memory.grow(1)*65536;
const names=Object.keys(e).filter(n=>n.startsWith("laser_test_"));
if(!names.length) throw Error("missing K vectors");
const view=new DataView(e.memory.buffer);
for (const name of names) {
    view.setUint32(at,0,true);
    if(e[name](at)!==0 || view.getUint8(at)!==1) throw Error(name);
}
console.log(names.length);
