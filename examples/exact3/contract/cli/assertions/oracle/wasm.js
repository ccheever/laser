const fs = require("node:fs");
const m = new WebAssembly.Module(fs.readFileSync("assertions.wasm"));
const api = new WebAssembly.Instance(m).exports;
const base = api.memory.grow(1)*65536;
const data = new DataView(api.memory.buffer);
let count = 0;
for (const line of fs.readFileSync("vectors.tsv","utf8").trimEnd().split("\n")) {
    let [kind, bytes, expected] = line.split("\t");
    if (kind !== "segment") continue;
    const s = Buffer.from(bytes,"hex");
    data.setUint32(base,base+12,true);
    data.setUint32(base+4,s.length,true);
    new Uint8Array(api.memory.buffer,base+12,s.length).set(s);
    data.setUint32(base+8,999,true);
    const status = api.laser_cli_validate_segment(base,base+8);
    if (status || data.getUint32(base+8,true) !== Number(expected))
        throw Error(line+" status "+status+" got "+data.getUint32(base+8,true));
    count++;
}
console.log(count+" wasm comparisons");
