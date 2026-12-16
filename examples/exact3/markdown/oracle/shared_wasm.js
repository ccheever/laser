const fs = require("node:fs");
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = k.memory.grow(1) * 65536;
const out = new Uint8Array(k.memory.buffer, p, 1);
const tests = Object.keys(k).filter(x => x.startsWith("laser_test_md_client_"));
if (!tests.length || tests.length !== Number(process.argv[3])) throw Error("missing tests "+tests);
for (const name of tests) {
    out[0]=0;
    if (k[name](p) || out[0]!==1) throw Error(name);
}
