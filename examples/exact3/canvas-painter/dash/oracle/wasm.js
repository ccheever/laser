const fs = require("node:fs");
const bytes = fs.readFileSync("accept.wasm");
const { memory, laser_dash_status } = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const pos = memory.grow(1) * 65536;
const data = new DataView(memory.buffer, pos);
const rows = fs.readFileSync(process.argv[2],"utf8").trim().split("\n");
for (const row of rows) {
    const [status,...src] = row.split(" ");
    data.setUint32(0,pos+16,true);
    data.setUint32(4,src.length,true);
    data.setUint32(8,42,true);
    src.forEach((v,i)=>data.setBigUint64(16+8*i,BigInt("0x"+v),true));
    const trap = laser_dash_status(pos,pos+8);
    if (trap || data.getUint32(8,true)!==Number(status)) throw Error(row);
}
console.log(rows.length+" wasm statuses");
