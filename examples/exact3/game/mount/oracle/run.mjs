import {readFileSync} from "node:fs";
const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync(process.argv[2]));
const addr=e.memory.grow(1)*65536;
const bytes=new Uint8Array(e.memory.buffer);
let count=0;
for(const name of Object.keys(e).filter(n=>n.startsWith("laser_test_"))){
  bytes[addr]=0;
  const status=e[name](addr);
  if(status!==0||bytes[addr]!==1) throw Error(name+" returned status "+status+" and value "+bytes[addr]);
  count++;
}
if(!count||count!==Number(process.argv[3]))throw Error("missing test exports");
console.log(count+" Wasm tests passed");
