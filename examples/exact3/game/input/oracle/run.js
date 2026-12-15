const {exports: e} = new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync(process.argv[2])));
const at = e.__heap_base.value;
e.memory.grow(1);
const out = new Uint8Array(e.memory.buffer, at, 4);
let count = 0;
for (const [key, fn] of Object.entries(e)) {
    if (!key.startsWith("laser_test_gi_")) continue;
    out.fill(0);
    const status = fn(at);
    if (status || out[0] !== 1) throw Error(key+" status "+status+" result "+out[0]);
    count++;
}
if (!count) throw Error("No tests");
console.log(count, "Wasm tests passed");
