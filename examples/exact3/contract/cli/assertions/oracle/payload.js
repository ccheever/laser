// Local fixed record arrays have no mutable slice in the Pilot. Exercise
// the typed array boundary with actual Wasm loans, including short ones.
module.exports=function payload(api,call,loan,words,bytes,hex,data,out,vector) {
    const rows=n=>{
        const buf=words(2*n);
        data.setUint32(buf.ptr+4,n,true);
        return buf;
    };
    const src=rows(5), dst=rows(5), storage=bytes(256), target=bytes(256);
    const put=(id,v,table=src,buf=storage)=>call("payload_put",id,hex(v),table,buf);
    const get=(id,table=src,cap=256)=>{
        call("payload_get",id,table,cap);
        return data.getBigUint64(out,true);
    };
    const state=words(6);
    const copy=(s=state,t=src,b=storage,d=dst,z=target)=>call("payload_snapshot",s,t,b,d,z);
    const ok=require("node:assert/strict");
    const value=vector||"0101";
    const n=value.length/2;
    ok.equal(put(0,value),1);
    ok.equal(put(1,"04"),1);
    ok.equal(put(2,"03"),1);
    ok.equal(put(3,value),1);
    ok.equal(get(3),BigInt(n+2)<<32n|BigInt(n));
    state.copy.set([2,1,1,1,2,3]);
    ok.equal(copy(),1);
    ok.equal(get(1,dst),1n<<32n|BigInt(n));
    ok.equal(Buffer.from(target.copy.subarray(0,n+1)).toString("hex"),"03"+value);
    state.copy[4]=0;
    state.copy[5]=1;
    ok.equal(copy(state,src,storage,dst,bytes(n+1)),1);
    ok.equal(copy(state,src,storage,dst,bytes(n)),0);
    if (vector) return;
    const init=rows(5), initial=bytes(1);
    ok.equal(call("payload_init",2,init,initial),1);
    ok.equal(initial.copy[0],4);
    ok.deepEqual(Array.from(init.copy),[1,0,0,1,0,1,0,0,0,0]);
    ok.equal(call("payload_init",0,rows(1),initial),1);
    ok.equal(call("payload_init",2,rows(4),initial),0);
    ok.equal(call("payload_init",0,rows(0),initial),0);
    ok.equal(call("payload_init",1,rows(3),bytes(0)),0);
    ok.equal(get(4),0n);
    ok.equal(get(0,rows(0)),0n);
    ok.equal(get(0,src,6),2n);
    ok.equal(get(0,src,5),0n);
    ok.equal(put(0,"04",rows(0)),0);
    ok.equal(put(4,"04"),0);
    ok.equal(put(0,"01"),0);
    ok.equal(put(0,"04",src,bytes(6)),2);
    ok.equal(get(0),2n);
    ok.equal(copy(words(1)),0);
    for(const phase of [0,2,3,4]) {
        state.copy[1]=phase;
        ok.equal(copy(),0);
    }
    state.copy[1]=1;
    ok.equal(copy(state,rows(0)),0);
    ok.equal(copy(state,src,storage,rows(4)),0);
    ok.equal(copy(state,src,bytes(5)),0);
    ok.equal(copy(state,src,bytes(6)),1);
    state.copy[0]=3;
    ok.equal(copy(),0);
    state.copy[0]=2;
    state.copy[5]=4;
    ok.equal(copy(),0);
    state.copy[5]=1;
    src.copy[5]=0;
    ok.equal(copy(),0);
    ok.equal(copy(loan(Uint32Array.of(0,1)),rows(1),bytes(0),rows(1),bytes(0)),1);
};
