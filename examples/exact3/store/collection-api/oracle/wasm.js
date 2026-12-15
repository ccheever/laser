const fs = require("node:fs");
const bytes = fs.readFileSync(process.env.S + "/" + (process.argv[2] || "run.wasm"));
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const p = w.__heap_base.value;
w.memory.grow(1);
let n = 0;
for (const [name, run] of Object.entries(w)) {
    if (!name.startsWith("laser_test_ca_")) continue;
    const result = new Uint8Array(w.memory.buffer, p, 1);
    result[0] = 0;
    if (run(p) !== 0 || result[0] !== 1) throw Error(name);
    n++;
}
if (!n) throw Error("missing exports");
console.log(n, "Wasm tests passed");

// wasm32 C ABI passes each fat slice indirectly as two little-endian
// words, pointing at the contiguous input and the two leased buffers.
const vectors = fs.readFileSync(process.env.S + "/vectors");
const heap = p + 32, words = 1500000;
const dst = heap + 8 * words, capacity = 262144;
const input = dst + capacity;
w.memory.grow(Math.ceil((input + vectors.length - w.memory.buffer.byteLength) / 65536));
const mem = new DataView(w.memory.buffer);
new Uint8Array(w.memory.buffer, input, vectors.length).set(vectors);
const put = (at, v) => mem.setUint32(at, v, true);
let count = 0;
const after = at => at + 13 + vectors.readUInt32LE(at+1) + vectors.readUInt32LE(at+9);
for (let at=0; at<vectors.length;) {
    let end = after(at);
    const op = vectors[at];
    count++;
    while (end < vectors.length && ((op===40 && vectors[end]>=41 && vectors[end]<=47) ||
           (op===50 && (vectors[end]===51 || vectors[end]===52)))) {
        count++;
        end = after(end);
    }
    put(p,input+at);
    put(p+4,end-at);
    put(p+8,heap);
    put(p+12,words);
    put(p+16,dst);
    put(p+20,capacity);
    put(p+24,0xffffffff);
    const status = w.laser_ca_replay(p,p+8,p+16,p+24);
    const failed = mem.getUint32(p+24,true);
    if (status || failed) throw Error(`Wasm operation ${op} at ${at} status ${status} case ${failed}`);
    at=end;
}
console.log(count, "Wasm vectors");
