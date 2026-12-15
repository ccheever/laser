import {readFileSync} from "node:fs";
const w=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2]))).exports;
const p=w.__heap_base.value;
w.memory.grow(1);
const mem=new DataView(w.memory.buffer);
let count=0;
for(const [name,fn] of Object.entries(w)){
    if(!name.startsWith("laser_test_ch_"))continue;
    mem.setUint32(p,0,true);
    const status=fn(p);
    const result=mem.getUint32(p,true);
    if(status!==0||result!==(name.endsWith("_messages")?0:1))throw Error(name+" "+status+" "+result);
    count++;
}
if(!count)throw Error("no tests");
console.log(count);
