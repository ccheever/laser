import {readFileSync as read, writeFileSync as write} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(read('fx.wasm'));
const inputs=['../vendor/math/mix','../vendor/core/sampling','definition']
    .map(name=>read(new URL(name+'.def',import.meta.url)));
const capacity=inputs.reduce((total,part)=>total+part.length,0);
const bytes=64+2*capacity;
if (w.memory.buffer.byteLength+bytes>2**32) throw Error('shader exceeds wasm32 span');
const base=w.memory.grow(Math.ceil(bytes/65536))*65536;
const mem=new Uint8Array(w.memory.buffer,base);
const slots=new Uint32Array(w.memory.buffer,base);
let output=64;
for (const [i,s] of inputs.entries()) {
    mem.set(s,output);
    slots.set([base+output,s.length],2*i);
    output+=s.length;
}
slots.set([base+output,capacity],6);
for (const [kind,name] of ['definition','full','local'].entries()) {
    const status=w.laser_fx_shader(base,base+8,base+16,kind,base+24,base+32);
    if(status||!slots[8]) throw new Error('shader generation failed '+name+' '+status);
    write(name+'.wgsl',mem.slice(output,output+slots[8]));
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
