import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const w=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2]))).exports;
export function memory(pages) {
    let cursor=w.__heap_base.value;
    w.memory.grow(pages);
    const m=new DataView(w.memory.buffer);
    function alloc(size) {
        const p=cursor;
        cursor+=(size+7)&~7;
        return p;
    }
    function slice(count,width) {
        const desc=alloc(8);
        m.setUint32(desc,alloc(count*width),true);
        m.setUint32(desc+4,count,true);
        return desc;
    }
    const ret=alloc(8);
    function call(name,...args) {
        m.setBigUint64(ret,0n,true);
        assert.equal(w["laser_ch_"+name](...args,ret),0,name);
        return m.getUint32(ret,true);
    }
    const bytes=desc=>new Uint8Array(w.memory.buffer,m.getUint32(desc,true),m.getUint32(desc+4,true));
    return {m,slice,call,bytes,ret};
}
