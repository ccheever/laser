const fs = require("node:fs");
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.env.S+"/device.wasm"))).exports;
const p = Number(m.__heap_base.value);
m.memory.grow(1);
let count = 0;
for (const name of Object.keys(m).filter(x=>x.startsWith("laser_test_gd_"))) {
    if (m[name](p) || !new Uint8Array(m.memory.buffer)[p]) throw Error(name);
    count++;
}
console.log(count, "wasm tests");
for(const [file,fn] of [["vectors","laser_gd_replay"],["sessions","laser_gd_sessions"]]){
    const data=fs.readFileSync(process.env.S+"/"+file);
    const w=p+64,buf=w+8000000,src=buf+512000;
    const pages=Math.ceil((src+data.length-m.memory.buffer.byteLength)/65536);
    if(pages>0)m.memory.grow(pages);
    const words=new Uint32Array(m.memory.buffer,p,8);
    words.set([w,2000000,buf,512000,src,data.length,0]);
    new Uint8Array(m.memory.buffer,src,data.length).set(data);
    const err=m[fn](p,p+8,p+16,p+24);
    if(err||words[6])throw Error(file+" trap "+err+" mismatch "+words[6]);
    let n=0;
    for(let i=0;i<data.length;n++){
        i+=file==="vectors"?12+data.readUInt32LE(i+4)+data.readUInt32LE(i+8):4+data.readUInt32LE(i);
    }
    console.log(n,"wasm",file);
}
