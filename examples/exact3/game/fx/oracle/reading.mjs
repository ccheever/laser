import {readFileSync as read} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(read('fx.wasm'));
const base=w.memory.grow(1)*65536;
for (const n of [0,1,24,2880,16384]) {
    const status=n?w.laser_fx_frame_report(n,base):w.laser_fx_digest(base);
    if(status) throw Error('reading status '+status);
    console.log(new DataView(w.memory.buffer).getBigUint64(base,true).toString(16).padStart(16,'0'));
}
