// Reuse one raw session. A reserve resets the previous bytes. Only
// accepted requests transfer the buffer to the queue.
import {readFileSync} from "node:fs";
import {join} from "node:path";
const noIO=()=>{throw Error("unexpected file access");};
const host=Object.fromEntries(["len","read","write","flush","truncate","files","allowance"].map(k=>[k,noIO]));
for(const [projected,file] of ["exact_collection_host.wasm","examples/projected_collection.wasm"].entries()){
    const {exports:w}=new WebAssembly.Instance(new WebAssembly.Module(readFileSync(join(process.argv[2],file))),{host});
    const s=w.collection_new(),raw=w.collection_raw(s);
    let next=0;
    for(const [op,size,fill] of [[3,4,0],[3,4,1],[3,4,0],[0,9,7],[12,3,11],[2,1,1],[255,1,3],[0,67108860,0],[1,0,0]]){
        const ptr=w.collection_input(raw,op,11n,12n,size);
        const initial=ptr?Array.from(new Uint8Array(w.memory.buffer,ptr,size)):[];
        if(ptr)new Uint8Array(w.memory.buffer,ptr,size).fill(fill);
        const first=w.collection_push(s,++next),second=w.collection_push(s,++next);
        const step=w.collection_step(s), ticket=w.collection_ticket(s);
        console.log(JSON.stringify([projected,op,size,fill,Number(!!ptr),initial,first,second,step,ticket]));
    }
    w.collection_drop(s);
}
