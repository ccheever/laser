import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const [file, rows, operation="metric"] = process.argv.slice(2);
const data = readFileSync(rows);
const words = operation==="frame" ? 25 : 21;
const {instance: {exports: api}} = await WebAssembly.instantiate(readFileSync(file));
const base = Number(api.__heap_base.value);
api.memory.grow(1+Math.ceil(data.length/65536));
const view = new DataView(api.memory.buffer);
const heap = new Uint8Array(view.buffer,base+128,data.length);
heap.set(data);
function slice(address, ptr, n) {
    view.setUint32(address,ptr,true);
    view.setUint32(address+4,n,true);
}
slice(base,base+128,data.length);
assert.equal(api["laser_lb_"+operation+"_check"](base,base+16),0);
if (!view.getUint8(base+16)) {
    let misses=0;
    for (let p=0;p<data.length;) {
        const n=data.readUInt32LE(p);
        slice(base,base+128+p+4,n);
        slice(base+8,base+24,words);
        assert.equal(api["laser_lb_"+operation+"_call"](base,base+8,base+16),0);
        assert.equal(view.getUint8(base+16),1);
        const differences=[];
        for (let i=0;i<words;++i) {
            const wanted=data.readInt32LE(p+4+n+i*4);
            const actual=view.getInt32(base+24+i*4,true);
            if (wanted!==actual) differences.push({i,wanted,actual});
        }
        if (differences.length && ++misses<=3) console.error({p,n,differences});
        p+=4+words*4+n;
    }
    console.error("Metric mismatches",misses);
    process.exit(1);
}
console.log("All metric results matched");
