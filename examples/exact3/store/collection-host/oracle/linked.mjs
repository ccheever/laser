import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import {memory} from "./abi.mjs";

const {m,slice,call,bytes,ret}=memory(3);
const projected=Number(process.argv[3]);
assert.equal(call("selected"),projected);
const q=slice(17,8), nodes=slice(65,4), words=slice(513,8);
const input=slice(1024,1), dst=slice(1024,1), state=slice(24,8), fields=slice(3,8);
const port=slice(2,8), h=slice(2048,8);
const records=file=>readFileSync("oracle/"+file+".jsonl","utf8").trim().split("\n").map(JSON.parse);
function reset(){
    assert.equal(call("reset",state),1);
    assert.equal(call("reset_queue",q,nodes,words),1);
}
function turn(value=0,packet=0n){return call("turn",state,q,nodes,words,value,packet);}
const diagnostics=records("details").filter(r=>r[0]===projected);
function checkDetail(rejected,expected){
    const address=m.getUint32(dst,true);
    assert.equal(call("report",state,rejected,BigInt(address),dst,fields),7);
    const ptr=m.getUint32(fields,true);
    assert.equal(m.getBigUint64(ptr,true),BigInt(address));
    assert.equal(m.getBigUint64(ptr+16,true),0n);
    const len=Number(m.getBigUint64(ptr+8,true));
    assert.equal(new TextDecoder().decode(new Uint8Array(m.buffer,address,len)),expected);
}
let rows=0;
for(const row of records("worker")){
    if(row[0]!==projected)continue;
    rows++;
    if(row.length===3){
        const n=call("refusal",row[1],dst);
        assert.equal(new TextDecoder().decode(bytes(dst).subarray(0,n)),row[2]);
        continue;
    }
    const [,op,tail,data,status,step,ticket,result,prep,receipt]=row;
    reset();
    m.setUint32(input+4,data.length,true);
    const n=call("reserve",op,0x9abcdef012345678n,0xfedcba9876543210n,BigInt(tail.length),input);
    assert.equal(n,data.length-tail.length);
    bytes(input).set(tail,n);
    assert.deepEqual([...bytes(input)],data);
    assert.equal(call("send",q,nodes,words,42,input),status);
    const [,which,body,rejected,reported]=diagnostics.shift();
    assert.deepEqual([which,body],[op,tail]);
    if(status===7)checkDetail(1,rejected);
    assert.equal(turn(),step);
    assert.equal(call("ticket",state),ticket);
    assert.equal(call("result",state,fields),result);
    checkDetail(0,reported);
    assert.equal(call("preparation",state),prep);
    assert.equal(call("receipt",state),receipt);
}
assert.equal(diagnostics.length,0);
// Open an engine boundary. Hand the queue's actual request to the
// decoder and return a Rust receipt as the dependency completion.
reset();
assert.equal(call("open",state,0,1),0);
const vectors=records("packets");
const [op,request,,,lease,receipt]=vectors.find(r=>r[0]===(projected?12:7)&&r[3]===8&&r.length===6);
m.setUint32(input+4,request.length+1,true);
bytes(input).set([op,...request]);
assert.equal(call("send",q,nodes,words,101,input),0);
bytes(input).fill(0);
const raw=slice(5,8), args=slice(3,8);
assert.equal(call("host",turn(),raw,state,q,args),3);
assert.equal(call("host",turn(),raw,state,q,args),1);
assert.equal(call("request",q,nodes,words,input),1);
assert.deepEqual([...bytes(input)],[op,...request]);
assert.equal(call("route",20,port,input,h),7);
const id=m.getBigUint64(m.getUint32(h,true)+40,true);
const body=slice(receipt.length-2,1);
bytes(body).set(receipt.slice(2));
assert.equal(call("view_finish",port,7,id,1,body,dst,h),0);
assert.equal(m.getUint32(ret+4,true),receipt.length);
assert.deepEqual([...bytes(dst).subarray(0,receipt.length)],receipt);
assert.equal(call("lease",port),lease);
const address=BigInt(m.getUint32(dst,true));
assert.equal(call("finish",state,projected,op,16,0,0,address,BigInt(receipt.length),0n,BigInt(lease)),0);
assert.equal(turn(),2);
assert.equal(call("ticket",state),101);
assert.equal(call("result",state,fields),0);
assert.equal(call("report",state,0,0n,input,fields),0);
const ptr=m.getUint32(fields,true);
assert.equal(m.getBigUint64(ptr,true),address);
assert.equal(m.getBigUint64(ptr+8,true),BigInt(receipt.length));
assert.equal(m.getBigUint64(ptr+16,true),projected?BigInt(lease):0n);
assert.equal(call("control_session",state,port,q,nodes,words,2,0n),26);
assert.equal(call("lease",port),0);
console.log(JSON.stringify({rows,opened_receipts:1}));
