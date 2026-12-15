import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const [file, rows] = process.argv.slice(2);
const data = readFileSync(rows);
const {instance: {exports: api}} = await WebAssembly.instantiate(readFileSync(file));
const base = Number(api.__heap_base.value);
api.memory.grow(1+Math.ceil(data.length/65536));
const view = new DataView(api.memory.buffer);
const input=base+65536;
const output=base+128;
new Uint8Array(view.buffer,input,data.length).set(data);
function slice(address, ptr, n) {
    view.setUint32(address,ptr,true);
    view.setUint32(address+4,n,true);
}
const names=["","laser_lb_finalize_vertical_flow","laser_lb_rebuild_vertical_overflow_and_scroll"];
let cases=0;
for(let p=0;p<data.length;) {
    const n=data.readUInt32LE(p), m=data.readUInt32LE(p+4);
    const call=api[names[data.readUInt32LE(p+8)]];
    const dst=new Uint32Array(view.buffer,output,m);
    dst.fill(0xababa);
    function request(count,cap){
        slice(base,input+p+8,count);
        slice(base+8,output,cap);
        assert.equal(call(base,base+8,base+16),0);
        return view.getUint32(base+16,true);
    }
    assert.equal(request(n-1,m),1);
    assert.equal(request(n,m-1),m+2);
    assert(dst.every(v=>v===0xababa));
    assert.equal(request(n,m),0);
    for(let j=0;j<m;j++) {
        const expected=data.readUInt32LE(p+8+4*(n+j));
        assert.equal(dst[j],expected,JSON.stringify({p,j,cases,expected,actual:dst[j]}));
    }
    cases++;
    p+=8+4*(n+m);
}
console.log("Vertical cases matched",cases);
