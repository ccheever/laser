import {readFileSync as read, writeFileSync as write} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(read('fx.wasm'));
const base=w.memory.grow(4)*65536;
const mem=new Uint8Array(w.memory.buffer,base);
const slots=new Uint32Array(w.memory.buffer,base);
for (const [i,name] of ['../vendor/math/mix','../vendor/core/sampling','definition'].entries()) {
    const s=read(new URL(name+'.def',import.meta.url));
    mem.set(s,256+16384*i);
    slots.set([base+256+16384*i,s.length],2*i);
}
slots.set([base+65536,32768],6);
for (const [kind,name] of ['definition','full','local'].entries()) {
    const status=w.laser_fx_shader(base,base+8,base+16,kind,base+24,base+32);
    if(status||!slots[8]) throw new Error('shader generation failed '+name+' '+status);
    write(name+'.wgsl',mem.slice(65536,65536+slots[8]));
}
// The core macro consumes type names. K supplies membership and order.
const kinds=['','Emit','Trail'];
const looks=[];
for (let i=0;;i++) {
    if (w.laser_fx_component(i,base)||slots[0]>=kinds.length||i>2) throw Error('component list');
    if (!slots[0]) break;
    looks.push(kinds[slots[0]]);
}
write('components.rs','components! { looks: ['+looks.join(',')+'], }\n');
