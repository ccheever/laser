const fs=require("node:fs");
const s=process.env.S;
const w=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(s+"/gm.wasm"))).exports;
const frames=fs.readFileSync(s+"/vectors");
const ptr=w.memory.grow(20)*65536;
const data=Buffer.from(w.memory.buffer);
let p=0,count=0;
while (p<frames.length) {
    const [op,cfg,n,status,m,k]=Array.from({length:6},(_,i)=>frames.readUInt32LE(p+i*4));
    p+=24;
    const src=ptr+32, dst=src+n;
    data.writeUInt32LE(src,ptr);
    data.writeUInt32LE(n,ptr+4);
    data.writeUInt32LE(dst,ptr+8);
    data.writeUInt32LE(m+1024,ptr+12);
    frames.copy(data,src,p,p+n);
    const code=w.laser_gm_call(op,cfg,ptr,ptr+8,ptr+16);
    if(code || data.readUInt32LE(ptr+16)!==m || data.readUInt32LE(ptr+20)!==status ||
        !data.subarray(dst,dst+m).equals(frames.subarray(p+n,p+n+m))) {
        throw Error("Wasm divergence at "+count+" op "+op+" code "+code);
    }
    count++;
    p+=n+m+k;
}
console.log(count+" Wasm vectors matched");
