import {readFileSync} from "node:fs";
import {join} from "node:path";

const details=process.argv[3]==="details";
const prefix=0x9abcdef012345678n, base=0xfedcba9876543210n;
const io = () => { throw Error("unexpected file access"); };
const host=Object.fromEntries(["len","read","write","flush","truncate","files","allowance"].map(k=>[k,io]));
for(const [projected,file] of ["exact_collection_host.wasm","examples/projected_collection.wasm"].entries()){
    const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync(join(process.argv[2],file)),{host});
    if(!details)for(const code of [0,1,2,3,4,5,6,7,8,9,10,11,0xffffffff]){
        const token=BigInt.asUintN(64,w.collection_refusal(code));
        const text=new Uint8Array(w.memory.buffer,Number(token>>32n),Number(token&0xffffffffn));
        console.log(JSON.stringify([projected,code,new TextDecoder().decode(text)]));
    }
    for(const op of [...Array.from({length:14},(_,i)=>i),255]){
        for(const tail of op===3 ? [[],[0,0,0],[0,0,0,0],[0,1,0,0],[0,0,0,0,0]] : [[1,2,3]]){
            const s=w.collection_new(),raw=w.collection_raw(s);
            const body=w.collection_input(raw,op,prefix,base,tail.length);
            if(!body)throw Error("unexpected refusal");
            const width=[0,1,4,5].includes(op)?4:op===10?16:[8,9].includes(op)||(projected&&[11,12].includes(op))?8:0;
            const bytes=new Uint8Array(w.memory.buffer,body-1-width,width+1+tail.length);
            bytes.set(tail,width+1);
            const data=Array.from(bytes);
            const status=w.collection_push(s,42);
            function reason(code){
                if(code!==7)return "";
                const [ptr,len]=new BigUint64Array(w.memory.buffer,w.details(raw),2);
                return new TextDecoder().decode(new Uint8Array(w.memory.buffer,Number(ptr),Number(len)));
            }
            const rejected=reason(status);
            const step=w.collection_step(s);
            const ticket=w.collection_ticket(s);
            const result=w.collection_result(s);
            const reported=reason(result);
            const preparation=w.collection_preparation(s);
            const receipt=w.collection_receipt(s);
            console.log(JSON.stringify(details?[projected,op,tail,rejected,reported]:[projected,op,tail,data,status,step,ticket,result,preparation,receipt]));
            w.collection_drop(s);
        }
    }
}
