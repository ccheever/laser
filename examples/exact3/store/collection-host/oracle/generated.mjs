import {readFileSync} from "node:fs";
import {memory} from "./abi.mjs";

// A single session exercises repeated ownership transfers. Retain the
// input address only between input() and the next push. A successful
// push transfers the buffer, so the next round reserves again.
const {m,slice,call,bytes}=memory(3);
const fail=()=>{throw Error("unexpected file access");};
const host=Object.fromEntries(["len","read","write","flush","truncate","files","allowance"].map(k=>[k,fail]));
const w=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(process.argv[3])),{host}).exports;
const count=Number(process.argv[4]);
const handle=w.collection_new(),raw=w.collection_raw(handle);
const buf=slice(128,1), state=slice(24,8), q=slice(17,8), nodes=slice(65,4), words=slice(65,8);
const provider=slice(5,8), port=slice(2,8), staged=slice(1,4);
const projected=call("selected");
const session=id=>call("session",id,provider,state,port,q,nodes,words,staged);
if(session(101n)!==101 || call("raw",provider)!==101)throw Error("attach");
const base=0x5ca1ab1e519d1ff0n;
let seed=0x519d1ff0;
function next(){
    seed^=seed<<13;
    seed^=seed>>>17;
    seed^=seed<<5;
    return seed>>>0;
}
let accepted=0, refused=0;
for(let i=0;i<count;i++){
    const op=i%2 ? next()%13 : (i>>>1)&255;
    const prefix=BigInt(next())<<32n|BigInt(next());
    const length=i%5===0 ? 4 : next()%64;
    const address=w.input(raw,128);
    const ptr=w.collection_input(raw,op,prefix,base, length);
    const width=call("prepare_input",projected,op,prefix,base,BigInt(length),staged,buf);
    const mismatch=why=>{throw Error(JSON.stringify({i,op,seed,prefix:String(prefix),length,why,frame:[...bytes(buf)]}));};
    if(!ptr || !width || ptr-address!==width)mismatch("input width");
    const size=width+length;
    const rust=new Uint8Array(w.memory.buffer,address,size);
    const data=bytes(buf);
    for(let j=0;j<width;j++)if(data[j]!==rust[j])mismatch("frame header");
    for(let j=width;j<size;j++){
        if(data[j]!==rust[j])mismatch("body initialization");
        data[j]=rust[j]=i%5===0?0:next();
    }
    m.setUint32(buf+4,size,true);
    const code=w.collection_push(handle,i);
    if(call("push_input",projected,q,nodes,words,i,staged,buf)!==code)mismatch("admission");
    if(call("turn",state,q,nodes,words,0,0n)!==w.collection_step(handle))mismatch("step");
    if(call("ticket",state)!==w.collection_ticket(handle))mismatch("ticket");
    m.setUint32(buf+4,128,true);
    if(code===0)accepted++;
    else refused++;
}
if(session(0n)!==101 || call("raw",provider)!==0)throw Error("detach");
w.collection_drop(handle);
console.log(JSON.stringify({seed:0x519d1ff0,accepted,refused}));
