import {readFileSync as read, writeFileSync as write} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(read('expand.wasm'));
const base=w.memory.grow(8)*65536;
const mem=new Uint8Array(w.memory.buffer,base);
const slots=new Uint32Array(w.memory.buffer,base);
const inputs=['../vendor/math/mix','../vendor/math/pose','../vendor/core/sampling','definition']
    .map(name=>read(new URL(name+'.def',import.meta.url)));
const builtins='fn min(a:f32,b:f32) fn max(a:f32,b:f32) fn select(f:f32,t:f32,c:bool) fn f32(x:u32) fn u32(x:f32) fn exp(x:f32) fn cos(x:f32) fn sin(x:f32) fn sqrt(x:f32) fn pow(x:f32,y:f32) ';
const defs=Buffer.concat([Buffer.from(builtins),...inputs]);
mem.set(defs,65536);
for (const [i,src] of inputs.entries()) {
    mem.set(src,256);
    slots.set([base+256,src.length,base+65536,defs.length,base+131072,16384,base+196608,262144,0]);
    const status=w.laser_gm_shader_fns(base,base+8,base+16,base+24,base+32);
    if (status||!slots[8]) throw new Error('shader expansion failed '+i+' '+status);
    const k=Buffer.from(mem.slice(196608,196608+slots[8])).toString()
        .replaceAll('gm_fx_','fx_').replaceAll('gm_pow(','gm_powf(')
        .replaceAll(', )',')').replaceAll('pub fn fx_', '@export_abi\npub fn fx_');
    write('part'+i+'.lsrk',k);
}
