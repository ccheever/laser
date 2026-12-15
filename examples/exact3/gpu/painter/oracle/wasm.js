const fs = require("node:fs");
const bytes = fs.readFileSync(process.env.S + "/painter.wasm");
const m = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const out = m.__heap_base.value;
m.memory.grow(1);
const mem = new Uint8Array(m.memory.buffer);
for (const row of fs.readFileSync("oracle/vectors.txt","utf8").trim().split("\n")) {
    const [tag,i,u,d] = row.split(" ");
    for (const [fn,answer] of [[m.laser_gp_unbounded,u],[m.laser_gp_reads_destination,d]]) {
        if (fn(+i,out) || String(Boolean(mem[out])) !== answer) throw Error(row);
    }
}
