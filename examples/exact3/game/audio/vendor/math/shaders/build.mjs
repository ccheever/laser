import {readFileSync as read,writeFileSync as write} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(read('expand.wasm'));
const base=w.memory.grow(8)*65536;
const mem=new Uint8Array(w.memory.buffer,base);
const slots=new Uint32Array(w.memory.buffer,base);
const source=name=>name==='sampling'?read('sampling.def'):read(new URL(name+'.def',import.meta.url));
const defs=Buffer.concat([Buffer.from('fn min(a:f32,b:f32) fn max(a:f32,b:f32) fn select(f:f32,t:f32,c:bool) fn f32(x:u32) fn u32(x:f32) '),...['mix','pose','ramp','sampling'].map(source)]);
let joined='';
for (const name of ['mix','pose','ramp','sampling']) {
    const s=source(name);
    mem.set(s,256);
    mem.set(defs,65536);
    slots.set([base+256,s.length,base+65536,defs.length,base+131072,16384,base+196608,262144,0]);
    const status=w.laser_gm_shader_fns(base,base+8,base+16,base+24,base+32);
    if (status||!slots[8]) throw new Error(`expansion failed for ${name}: ${status}`);
    const generated=Buffer.from(mem.slice(196608,196608+slots[8])).toString();
    const literal=Array.from(s,b=>'\\x'+b.toString(16).padStart(2,'0')).join('');
    joined+=generated+'\n'+`pub fn gm_${name}_text(edit dst: Slice[u8]) -> GMText:\n\treturn gm_typed(text: b"${literal}", edit dst:)\n`;
}
write('definitions.lsrk',joined);
