// Run the math provider's K expander only for the two interpolation modules.
import {readFileSync as read,writeFileSync as write} from 'node:fs';
const dir='vendor/game/math/shaders/';
const {instance:{exports:w}}=await WebAssembly.instantiate(read(process.env.S+'/expand.wasm'));
const base=w.memory.grow(8)*65536;
const bytes=new Uint8Array(w.memory.buffer,base);
const words=new Uint32Array(w.memory.buffer,base);
const inputs=['mix','pose'].map(name=>read(dir+name+'.def'));
const defs=Buffer.concat([Buffer.from('fn min(a:f32,b:f32) fn max(a:f32,b:f32) fn select(f:f32,t:f32,c:bool) fn f32(x:u32) fn u32(x:f32) '),...inputs]);
let out='';
for(const s of inputs){
  bytes.set(s,256);
  bytes.set(defs,65536);
  words.set([base+256,s.length,base+65536,defs.length,base+131072,16384,base+196608,262144,0]);
  const code=w.laser_gm_shader_fns(base,base+8,base+16,base+24,base+32);
  if(code||!words[8]) throw Error('K shader expansion failed');
  out+=Buffer.from(bytes.slice(196608,196608+words[8])).toString()+'\n';
}
write(process.env.S+'/definitions.lsrk',out.trimEnd()+'\n');
