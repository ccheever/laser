import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const w=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[2]))).exports;
let cursor=w.__heap_base.value;
w.memory.grow(1100);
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
const q=slice(17,8), nodes=slice(36001,4), words=slice(8500001,8), data=slice(4200,1);
const mem=new Uint8Array(w.memory.buffer,m.getUint32(data,true),4200);
const slot=i=>Number(m.getBigUint64(m.getUint32(q,true)+i*8,true));
const dispatch=(v=0,p=0)=>call("dispatch",q,nodes,words,v,BigInt(p));
let traces=0,steps=0,commands=0,requests=0;
for(const events of JSON.parse(readFileSync("oracle/traces.json","utf8"))) {
    assert.equal(call("reset_queue",q,nodes,words),1);
    let active=false,cmd=0,held=0,reply=0;
    for(const [op,arg,value,v,hash,packet,bytes] of events) {
        if(op===20) {
            mem.fill(0);
            mem.set(Buffer.from(bytes,"hex"));
            m.setUint32(data+4,v,true);
            for(let i=0;i<packet;i++) {
                assert.equal(call("enqueue",q,nodes,words,arg,value+i,data),1);
                requests++;
            }
        } else if(op===21) {
            assert.equal(call("queue_control",q,nodes,words,arg),1);
        } else {
            if(!active)cmd=dispatch();
            active=true;
            if(op>=4) {
                commands++;
                assert.equal(cmd,op);
                if(op<=8)assert.equal(slot(5),arg);
                if(op<=7) {
                    mem.fill(255);
                    m.setUint32(data+4,arg,true);
                    assert.equal(call("request",q,nodes,words,data),1);
                    let h=0;
                    for(let i=0;i<arg;i++)h=(Math.imul(h,31)+mem[i])>>>0;
                    assert.equal(h,hash);
                    reply=v;
                }
                cmd=dispatch(value,packet);
            } else {
                steps++;
                active=false;
                if(cmd===11){held=reply;cmd=1;}
                if(cmd===12)cmd=1;
                if(cmd===13){reply=held;cmd=3;}
                assert.equal(cmd,op);
                if(cmd===3){assert.equal(slot(4),arg);assert.equal(reply,value);}
            }
        }
    }
    assert.equal(active,false);
    traces++;
}
console.log(JSON.stringify({traces,steps,commands,requests}));
