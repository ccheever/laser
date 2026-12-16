import {readFileSync} from "node:fs";
import {join} from "node:path";
import assert from "node:assert/strict";
function worker(file) {
    // The Rust worker numbers the manifest slots 0 and 1, then its pool.
    const files = [];
    let w;
    const memory=(ptr,len)=>new Uint8Array(w.memory.buffer,ptr,len);
    const resize=(i,n)=>{
        const bytes=new Uint8Array(n),old=files[i];
        bytes.set(old.subarray(0,n));
        files[i]=bytes;
    };
    let count;
    const host={
        files:()=>count,allowance:()=>-1n,
        len:i=>BigInt(files[Number(i)].length),
        read(i,offset,p,n){
            const at=Number(offset),bytes=files[Number(i)];
            if(at+n>bytes.length)return -2;
            memory(p,n).set(bytes.subarray(at,at+n));
            return 0;
        },
        write(i,offset,p,n){
            const id=Number(i),at=Number(offset);
            if(at+n>files[id].length)resize(id,at+n);
            files[id].set(memory(p,n),at);
            return 0;
        },
        truncate(i,n){resize(Number(i),Number(n));return 0;},
        flush:()=>0
    };
    w=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(file)),{host}).exports;
    count=w.pool();
    for(let i=0;i<count+2;i++)files.push(new Uint8Array());
    const session=w.collection_new(),raw=w.collection_raw(session);
    assert.equal(w.collection_open(session,1n),0);
    w.collection_control(session,3,17n);
    function run(frame,ticket){
        const p=w.input(raw,frame.length);
        assert.ok(p);
        memory(p,frame.length).set(frame);
        const debt=w.debt(raw,0),status=w.collection_push(session,ticket);
        const step=w.collection_step(session);
        const result=w.collection_result(session);
        const [address,size,lease]=new BigUint64Array(w.memory.buffer,w.details(raw),3);
        const bytes=memory(Number(address),Number(size)).slice();
        const preparation=w.collection_preparation(session);
        const receipt=w.collection_receipt(session);
        return {debt,status,step,ticket:w.collection_ticket(session),result,bytes,lease,preparation,receipt};
    }
    return {run,drop:()=>w.collection_drop(session)};
}

// The outside engine supplies the body of an empty window from the
// packet oracle. Only its per-open lease changes. Each eight-call cycle
// asks for one open, a duplicate, a miss, a close, then four bad demands.
const packets=readFileSync("oracle/packets.jsonl","utf8").trim().split("\n").map(JSON.parse);
const seed=0x5ca1ab1e;
function stream(projected) {
    const op=projected?12:7;
    const packet=packets.find(r=>r[0]===op && r[3]===8 && r.length===6);
    const open=Uint8Array.of(op,...packet[1]);
    const receipt=Uint8Array.from(packet[5].slice(2));
    const close=new Uint8Array(9);
    close[0]=projected?11:9;
    let rng=seed;
    function next(){
        rng^=rng<<13; rng^=rng>>>17; rng^=rng<<5;
        return rng>>>0;
    }
    const identity=new DataView(open.buffer);
    const number=open.length-8;
    const invalid=[0x8000000000000000n,0x7ff0000000000000n,0xfff0000000000000n,0x7ff8000000000001n];
    return i=>{
        const slot=i%8;
        const lease=BigInt(Math.floor(i/8)+1);
        if(slot===0){
            const request=BigInt(next())<<32n|BigInt(next())|1n;
            if(projected)identity.setBigUint64(1,request);
            new DataView(close.buffer).setBigUint64(1,projected?request:lease);
            new DataView(receipt.buffer).setBigUint64(8,lease);
            const bits=i===0?0n:i===8?1n:((BigInt(next())<<32n|BigInt(next()))&0x7fefffffffffffffn);
            identity.setBigUint64(number,bits);
            return [open,1,receipt];
        }
        if(slot===1)return [open,2,Uint8Array.of(23)];
        if(slot===2)return [projected?Uint8Array.of(11,0,0,0,0,0,0,0,0):close.subarray(0,8),0,null];
        if(slot===3)return [close,0,null];
        identity.setBigUint64(number,invalid[slot-4]);
        return [open,0,null];
    };
}

if(process.argv[2]==="--record"){
    for(const [projected,file] of ["exact_collection_host.wasm","examples/projected_collection.wasm"].entries()){
        const s=worker(join(process.argv[3],file)),next=stream(projected);
        for(let i=0;i<16;i++){
            const [frame,outcome,body]=next(i);
            const r=s.run(frame,i+1);
            assert.equal(r.status,0);
            console.log(JSON.stringify([projected,[...frame],outcome,[...body??[]],r.debt,r.step,r.ticket,
                r.result,[...r.bytes],Number(r.lease),r.preparation,r.receipt]));
        }
        s.drop();
    }
}else{
    const {memory}=await import("./abi.mjs");
    const {m,slice,call,bytes}=memory(3);
    const projected=call("selected"),next=stream(projected),s=worker(process.argv[3]);
    const state=slice(24,8),q=slice(17,8),nodes=slice(65,4),words=slice(65,8);
    const raw=slice(5,8),port=slice(2,8),staged=slice(1,4),fields=slice(3,8);
    const input=slice(128,1),h=slice(1024,8),body=slice(128,1),work=slice(128,1),bank=slice(160,1);
    const at=desc=>m.getUint32(desc,true);
    const field=i=>m.getBigUint64(at(fields)+8*i,true);
    const turn=(value=0)=>call("turn",state,q,nodes,words,value,0n);
    assert.equal(call("session",1n,raw,state,port,q,nodes,words,staged),1);
    assert.equal(call("store",raw,state,33,1n,fields),33);
    assert.equal(call("store_done",raw,state,33,0,0n),34);
    assert.equal(call("store_done",raw,state,34,0,0n),0);
    assert.equal(call("control_session",state,port,q,nodes,words,3,17n),0);
    let ok=0,refused=0;
    for(let i=0;i<Number(process.argv[4]);i++){
        const [frame,outcome,payload]=next(i);
        const r=s.run(frame,i+1);
        const fail=why=>{throw Error(JSON.stringify({seed,i,why,projected,frame:[...frame]}));};
        m.setUint32(input+4,frame.length,true);
        bytes(input).set(frame);
        if(call("send",q,nodes,words,i+1,input)!==r.status)fail("push");
        bytes(input).fill(0);
        if(turn()!==24 || turn(r.debt)!==20 || !call("request",q,nodes,words,input))fail("turn");
        const cmd=call("route",20,port,input,h);
        if((i%8<2 && cmd!==7) || (i%8===3 && cmd!==9))fail("engine command");
        if(cmd===9 && m.getBigUint64(at(h)+40,true)!==BigInt(Math.floor(i/8)+1))fail("lease to close");
        m.setUint32(body+4,payload?.length??0,true);
        if(payload)bytes(body).set(payload);
        if(call("complete_view",state,bank,port,frame[0],cmd,outcome,body,work,h)!==0)fail("completion");
        bytes(body).fill(0);
        bytes(work).fill(0);
        if(turn()!==r.step || call("ticket",state)!==r.ticket)fail("publication");
        if(call("payload_result",state,bank,at(bank),fields)!==r.result)fail("status");
        const address=Number(field(0)),length=Number(field(1));
        if(length!==r.bytes.length || field(2)!==r.lease || (!length && address))fail("fields");
        const got=new Uint8Array(m.buffer,address,length);
        for(let j=0;j<length;j++)if(got[j]!==r.bytes[j])fail("byte "+j);
        if(call("preparation",state)!==r.preparation || call("receipt",state)!==r.receipt)fail("followup");
        if(r.result===0)ok++; else refused++;
    }
    s.drop();
    console.log(JSON.stringify({seed,ok,refused}));
}
