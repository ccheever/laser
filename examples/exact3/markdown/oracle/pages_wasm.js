const fs = require("node:fs");
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = k.memory.grow(1) * 65536;
const out = new Uint32Array(k.memory.buffer, p, 1);
const status = k.laser_pg_tests(p);
if (status || out[0]) throw Error("paged test failure "+status+" / "+out[0]);
console.log("matched paged tests on Wasm32");
