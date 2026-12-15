import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const [file, rows] = process.argv.slice(2);
const data = readFileSync(rows);
const {instance: {exports: api}} = await WebAssembly.instantiate(readFileSync(file));
const base = Number(api.__heap_base.value);
api.memory.grow(1 + Math.ceil(data.length/65536));
const view = new DataView(api.memory.buffer);
const input = base+8192;
new Uint8Array(view.buffer,input,data.length).set(data);
function slice(address, ptr, n) {
    view.setUint32(address,ptr,true);
    view.setUint32(address+4,n,true);
}
let progress = 0;
for (let pos=0;pos<data.length;){
    const n=data.readUInt32LE(pos);
    slice(base,input+pos,n);
    assert.equal(api.laser_lb_trim_check(base,base+8),0);
    assert.equal(view.getUint8(base+8),1,JSON.stringify({pos,progress}));
    progress++;
    pos+=n;
}
console.log("All trim results matched",progress);

// Drive the actual public entry through every traced request, starting at
// zero capacity. Compare complete pre-retry buffers on all growth requests.
const store=base+128, results=base+4096;
const state=new Uint32Array(view.buffer,store,768);
const edges=new Uint32Array(view.buffer,results,768);
function poll(tag,ptr,n,capacity) {
    slice(base,ptr,n);
    slice(base+8,store,capacity);
    slice(base+16,results,capacity);
    assert.equal(api.laser_lb_block_margin_trim_resolve(tag,base,base+8,base+16,base+24),0);
    return view.getUint32(base+24,true);
}
let growth=0;
for (let pos=0;pos<data.length;){
    const n=data.readUInt32LE(pos);
    const tag=data.readUInt32LE(pos+4);
    const visits=data.readUInt32LE(pos+8);
    const status=data.readUInt32LE(pos+12);
    const count=data.readUInt32LE(pos+16);
    let p=pos+20, capacity=0;
    state.fill(0);
    edges.fill(0);
    for(let i=0;i<visits;i++) {
        const size=data.readUInt32LE(p);
        const ptr=input+p+4;
        if (i) {
            for (let k=0;k<3;k++) {
                assert.equal(state[k+6],view.getUint32(ptr+k*4,true));
                view.setUint32(ptr+k*4,state[k+6]+1,true);
                assert.equal(poll(tag,ptr,size,capacity),6);
                view.setUint32(ptr+k*4,state[k+6],true);
            }
        }
        for (;;) {
            const before=state.slice(0,capacity), draft=edges.slice(0,capacity);
            const r=poll(tag,ptr,size,capacity);
            if (r>=16) {
                assert.deepEqual(before,state.slice(0,capacity));
                assert.deepEqual(draft,edges.slice(0,capacity));
                assert(r>capacity && r<=state.length);
                capacity=r;
                if (i) growth++;
                continue;
            }
            assert.equal(r,i+1<visits ? 1 : status);
            assert.equal(state[9],i+1<visits ? 0 : count);
            if (i+1===visits) assert.equal(poll(tag,ptr,size,capacity),6);
            break;
        }
        p+=4+size;
    }
    for (let i=0;i<3*count;i++) assert.equal(edges[i],data.readUInt32LE(p+4*i));
    assert.equal(p+count*12,pos+n);
    pos+=n;
}
assert(growth>0);
console.log("Midwalk capacity retries",growth);
