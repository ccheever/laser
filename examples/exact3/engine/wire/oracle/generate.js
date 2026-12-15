const fs = require('node:fs');
const root = process.env.LANE_ROOT;
const build = root+'/scratch/generator/';
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(build+'generator.wasm'))).exports;
const table = fs.readFileSync(root+'/rust/engine/wire/tables/actor_v2.toml');
api.memory.grow(2);
const p=api.__heap_base.value;
const buf=Buffer.from(api.memory.buffer);
const words=new Uint32Array(api.memory.buffer,p);
words.set([p+32,table.length,p+65536,65536]);
table.copy(buf,p+32);
for (const js of [0,1]) {
  const status=api.laser_wire_generate(p,js,p+8,p+16);
  if(status || !words[4]) throw Error('generation failed '+status);
  fs.writeFileSync(build+(js?'wire.mjs':'schema.lsrk'),buf.subarray(p+65536,p+65536+words[4]));
}
