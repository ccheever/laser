const fs = require("node:fs");
const bytes = fs.readFileSync(process.env.S + "/exgl.wasm");
const m = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const base = m.__heap_base.value;
m.memory.grow(1);
const mem = Buffer.from(m.memory.buffer);
function loan(i, address, length) {
    mem.writeUInt32LE(address, base + i);
    mem.writeUInt32LE(length, base + i + 4);
    return base + i;
}
const input = base + 64, words = base + 1024, encoded = base + 2048;
for (const row of fs.readFileSync("oracle/exgl.txt", "utf8").trimEnd().split("\n")) {
    const [hex, n, doc, wire] = row.split(" ");
    const src = Buffer.from(hex, "hex");
    src.copy(mem,input);
    const status = m.laser_gp_decode_exgl(loan(0,input,src.length), loan(8,words,256), base+16);
    if (status || mem.readBigInt64LE(base+16) !== BigInt(n)) throw Error(row);
    if (+n < 0) {
        const err = m.laser_gp_exgl_error(-n, loan(0,encoded,64), base+16);
        const length = mem.readUInt32LE(base+16);
        if (err || mem.toString("hex",encoded,encoded+length) !== doc) throw Error(row);
        continue;
    }
    if (mem.toString("hex",words,words+4*n) !== doc) throw Error(row);
    const result = m.laser_gp_encode_exgl_v3(loan(0,words,+n),loan(8,encoded,512),base+16);
    const size = Number(mem.readBigInt64LE(base+16));
    if (result || mem.toString("hex",encoded,encoded+size) !== wire) throw Error(row);
}
