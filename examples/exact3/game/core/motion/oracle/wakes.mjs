import {readFileSync as read, readdirSync} from "node:fs";
import assert from "node:assert/strict";
const {instance:{exports:w}}=await WebAssembly.instantiate(read("motion.wasm"));
const base=w.memory.grow(32)*65536;
const mem=new DataView(w.memory.buffer);
const root=base, batch=base+8, prior=base+16, key=base+24, fields=base+32;
const answer=base+64;
function loan(ptr,start,len) {
    mem.setUint32(ptr,base+start,true);
    mem.setUint32(ptr+4,len,true);
    return base+start;
}
loan(root,65536,32768);
const b=loan(batch,65536*5,32768);
const previous=loan(prior,65536*9,32768);
const bytes=loan(key,65536*13,0);
const result=loan(fields,65536*14,6);
function call(name,...args) {
    mem.setBigUint64(answer,0n,true);
    assert.equal(w['laser_gc_'+name](...args,answer),0,name);
    return mem.getBigUint64(answer,true);
}
const motion=(name,...args)=>call('motion_'+name,...args);
const field=i=>mem.getBigUint64(result+8*i,true);
const empty=loan(root,65536,0);
assert.equal(motion('replay',root,root),0n);
assert.equal(motion('retain',root,0,46),46n);
assert.equal(motion('running',root,16,1n,0),0n);
assert.equal(motion('end',root,16),0n);
loan(root,65536,20);
mem.setBigUint64(empty,17n,true);
assert.equal(motion('copy',root,batch),0n);
mem.setBigUint64(empty,16n,true);
assert.equal(motion('copy',root,batch),1n);
loan(root,65536,32768);
let frames=0,staged=0,seen=0;
for(const file of readdirSync(".").filter(f=>/^bell_.*\.bin$/.test(f)).sort()) {
    const fault=[0,3,4,5][file.split('_')[1]];
    const data=read(file);
    const rows=new Uint32Array(data.buffer,data.byteOffset,data.length/4);
    let at=0;
    new Uint8Array(w.memory.buffer,previous,262144).fill(0);
    assert.equal(motion('init',root,1,fault),1n);
    while(at<rows.length) {
        const [before,serial,n,work,storage,have,latest,tick,moving,count]=rows.slice(at,at+10);
        at+=10;
        assert.notEqual(motion('begin',root,batch,BigInt(before)),0n);
        for(let i=0;i<n;i++) {
            const [source,id,look,end]=rows.slice(at,at+4);
            at+=4;
            assert.equal(motion('stage',root,batch,source,0,id,0,key,BigInt(look),+(end!==0),BigInt(end)),0n);
        }
        assert(motion('seal',root,batch,prior)>0n);
        assert.equal(motion('publish',root,batch,prior,BigInt(serial)),1n);
        if(motion('replay',root,batch)) {
            new Uint8Array(w.memory.buffer,previous,262144).set(new Uint8Array(w.memory.buffer,b,262144));
        }
        assert.equal(call('sim_deadline_work',root),BigInt(work));
        assert.equal(call('sim_deadline_storage',root),BigInt(storage));
        let p=Number(call('sim_looks_until',root,BigInt(serial)));
        assert.equal(+(p!==0),have);
        assert.equal(motion('end',root,p),BigInt(latest));
        assert.equal(call('sim_tracks_moving',root,BigInt(serial),BigInt(tick),0,1,fault)===1n,!!moving);
        for(let i=0;i<count;i++) {
            assert.equal(motion('running',root,p,BigInt(tick),0),1n);
            assert.equal(motion('row',root,p,fields),1n);
            assert.equal(field(1),BigInt(rows[at++]));
            assert.equal(field(4),BigInt(rows[at++]));
            p=Number(motion('next',root,p));
        }
        assert.equal(motion('running',root,p,BigInt(tick),0),0n);
        frames++;
        staged+=n;
        seen+=count;
    }
}
console.log(frames,'Wasm frames',staged,'staged',seen,'running');

// Stress the physical key chains with binary prefixes and changing tails.
// The independent reference orders ties by Rust's (scope, bytes, look).
assert.equal(motion('init',root,1,0),1n);
const active=new Map();
let seed=47;
const next=()=>seed=(Math.imul(seed,1664525)+1013904223)>>>0;
const keys=Array.from({length:100},(_,i)=>Buffer.from(Array.from({length:[0,1,7,8,9,63,64,65,129][i%9]},()=>next()>>>24)));
function setKey(k) {
    mem.setUint32(key+4,k.length,true);
    new Uint8Array(w.memory.buffer,bytes,k.length).set(k);
}
let checked=0;
for(let frame=0;frame<128;frame++) {
    assert.equal(motion('begin',root,batch,BigInt(frame)),1n);
    for(let i=0;i<32;i++) {
        const id=(next()>>>16)%keys.length;
        const k=keys[id];
        const look=BigInt(id%5);
        const token=[id%3,id%7,k.toString('hex'),look].join('/');
        const end=(next()>>>24)%8;
        const has=(next()>>>31)===0;
        setKey(k);
        assert.equal(motion('stage',root,batch,1,1,id%3,id%7,key,look,+has,BigInt(end)),0n);
        if(has) active.set(token,{id,k,look,end});
        else active.delete(token);
    }
    assert(motion('seal',root,batch,prior)>0n);
    assert.equal(motion('publish',root,batch,prior,BigInt(frame+1)),1n);
    let p=Number(motion('seen',root));
    const ordered=Array.from(active.values()).sort((a,b)=>b.end-a.end || a.id%3-b.id%3 || a.id%7-b.id%7 || Buffer.compare(a.k,b.k) || Number(a.look-b.look));
    for(const {id,k,look,end} of ordered) {
        assert.equal(motion('row',root,p,fields),1n);
        assert.deepEqual(Array.from({length:6},(_,i)=>field(i)),[1n,BigInt(id%3),BigInt(id%7),look,BigInt(end),BigInt(k.length)]);
        setKey(Buffer.alloc(k.length));
        assert.equal(motion('key',root,p,key),1n);
        assert.deepEqual(Buffer.from(w.memory.buffer,bytes,k.length),k);
        p=Number(motion('next',root,p));
        checked++;
    }
    assert.equal(p,0);
}
console.log(checked,'Wasm binary keys across 4096 edits');
