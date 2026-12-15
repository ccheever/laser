import {readFileSync as read} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(read('mut.wasm'));
const base=w.memory.grow(1)*65536;
const byte=new Uint8Array(w.memory.buffer,base);
for (const name of process.argv.slice(2)) {
    byte[0]=255;
    const status=w['laser_'+name](base);
    console.log(status?'trap '+status:byte[0]===0?'false':'true');
}
