// Exercise the actual Wasm ABI. Arguments are written as binary32 words so
// the captured vectors keep both signs of zero through JSON serialization.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const load=name=>new WebAssembly.Instance(new WebAssembly.Module(readFileSync(name))).exports;
const rust=load('stock.wasm');
const bits=x=>new Uint32Array(new Float32Array([x]).buffer)[0];
const asFloat=x=>new Float32Array(new Uint32Array([x]).buffer)[0];
const tiny=asFloat(1);
const bias=[];
for (const raw of [0,-0,tiny,-tiny]) for (const swept of [0,1]) {
    const args=[raw,-1,1.297,tiny,tiny,1.213,Infinity,swept];
    bias.push({args:args.map(bits),expected:rust.bias(...args)>>>0});
}
const bounds=[];
for (const planar of [0,1]) for (const [kind,a,b,d] of [
    [4,[-0,-0,-0],[0,0,0],0], [2,[-0,1,-0],[0,0,0],0],
    [0,[-0,-0,0],[1,0,0],2], [4,[0,0,0],[0,-0,1],0],
    [4,[0,-0,0],[-0,0,1],0], [5,[-0,0,-0],[0,0,0],-0],
    [4,[-0,0,0],[0,1,1],0], [0,[0,-0,0],[1,-0,-0],2],
]) {
    const expected=Array.from({length:6},(_,i)=>rust.bounds(kind,...a,...b,d,planar,i)>>>0);
    bounds.push({kind,a:a.map(bits),b:b.map(bits),d:bits(d),planar,expected});
}
const vectors={bias,bounds};
if (process.argv[2]==='--capture') {
    console.log(JSON.stringify(vectors,null,2));
    process.exit(0);
}
assert.deepEqual(vectors,JSON.parse(readFileSync(new URL('target-vectors.json',import.meta.url))));
const k=load(process.argv[2]);
const p=k.memory.grow(1)*65536;
const u32=new Uint32Array(k.memory.buffer,p);
const failures=[];
for (const {args,expected} of bias) {
    assert.equal(k.laser_pc_contact_bias(...args.map(asFloat),p),0);
    if (expected!==u32[0]) failures.push({op:'contact_bias',args,expected,got:u32[0]});
}
for (const {kind,a,b,d,planar,expected} of bounds) {
    // GMV3 inputs, then two (pointer, length) pairs and an aligned PcRequest.
    u32.set([...a,...b,p+256,0,p+256,245]);
    assert.equal(k.laser_pc_request_new(kind,p,p+12,asFloat(d),planar,p+24,p+32,p+48),0);
    assert.equal(u32[12],0);
    const got=Array.from(u32.slice(24,30));
    if (got.some((word,i)=>word!==expected[i])) failures.push({op:'bounds',kind,a,b,expected,got});
}
assert.equal(failures.length,0,JSON.stringify(failures.slice(0,3)));
console.log(JSON.stringify({contact_bias:bias.length,bounds:bounds.length}));
