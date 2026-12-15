import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const [file,inputs,entry,words]=process.argv.slice(2);
const {instance:{exports:api}}=await WebAssembly.instantiate(readFileSync(file));
const base=Number(api.__heap_base.value);
const raw=readFileSync(inputs);
const width=Number(words);
const output=base+32;
const start=output+width*4;
api.memory.grow(1+Math.ceil((raw.length+width*4)/65536));
const view=new DataView(api.memory.buffer);
new Uint8Array(view.buffer,start,raw.length).set(raw);
const set=(p,n)=>view.setUint32(p,n,true);
set(base+8,output);
set(base+12,width);
if(api["laser_lb_"+entry+"_contract"]){
    assert.equal(api["laser_lb_"+entry+"_contract"](base+16),0);
    assert.equal(view.getUint8(base+16),1);
}
let failures=0,counts={},seen=0;
for(let p=0;p<raw.length;){
    const n=raw.readUInt32LE(p);
    p+=4;
    set(base,start+p);
    set(base+4,n);
    assert.equal(api["laser_lb_"+entry+"_call"](base,base+8,base+16),0,"trap "+p);
    assert.equal(view.getUint8(base+16),1,"rejected "+p);
    const differences=[];
    for(let i=0;i<width;++i){
        let expected=raw.readInt32LE(p+n+4*i);
        let got=view.getInt32(output+4*i,true);
        if(expected!==got) differences.push([i,expected,got]);
    }
    let tag=raw.readUInt32LE(p);
    if(differences.length){
        counts[tag]=(counts[tag]||0)+1;
        if(counts[tag]<=2) console.error({tag,p,n,differences,input:[...new Int32Array(raw.buffer,raw.byteOffset+p,Math.min(72,n/4))]});
        failures++;
    }
    p+=n+width*4;seen++;
    assert(p<=raw.length);
}
assert.equal(failures,0,JSON.stringify(counts));
assert(seen);
console.log(seen);
