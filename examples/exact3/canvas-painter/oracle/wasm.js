const fs = require("node:fs");
const s = process.env.S;
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(s+"/solid.wasm"))).exports;
const p = m.__heap_base.value;
m.memory.grow(1);
const u = new Uint32Array(m.memory.buffer);
const float = i => new Float32Array(Uint32Array.of(i).buffer)[0];
u[p/4]=p+16;
u[p/4+1]=4;
for(const row of fs.readFileSync("oracle/solid.txt","utf8").trim().split("\n")){
    const v=row.split(" ").map(Number);
    if(m.laser_cp_solid(...v.slice(0,5).map(float),v[5],p,p+12))throw Error(row);
    if(!v.slice(6).every((n,i)=>n===u[p/4+3+i]))throw Error(row);
}
