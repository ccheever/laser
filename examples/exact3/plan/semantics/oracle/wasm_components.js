// Exercise the shared table modules through the same component ABI as Rust.
const fs = require("node:fs");
const zlib = require("node:zlib");
const path = require("node:path");
const source = zlib.gunzipSync(fs.readFileSync(path.join(__dirname, "components.txt.gz"))).toString();
const moduleK = new WebAssembly.Module(fs.readFileSync("replay.wasm"));
const x = new WebAssembly.Instance(moduleK).exports;
const slot = x.__heap_base.value;
x.memory.grow(1);
let checks = 0;
for (const [, data, op, id, expected] of source.matchAll(/plan_semantics_component_call\(data: b"([^"]*)", op: (\d+), id: (\d+)\)==(\d+)/g)) {
    const bytes = Buffer.from(data.replaceAll("\\x", ""), "hex");
    if (bytes.length * 4 !== data.length) throw Error("invalid fixture");
    const view = new DataView(x.memory.buffer);
    view.setUint32(slot, slot + 16, true);
    view.setUint32(slot + 4, bytes.length, true);
    new Uint8Array(x.memory.buffer, slot + 16, bytes.length).set(bytes);
    const status = x.laser_plan_semantics_component_call(slot, Number(op), Number(id), slot + 8);
    const result = new DataView(x.memory.buffer).getBigUint64(slot + 8, true);
    if (status || result !== BigInt(expected))
        throw Error(`case ${checks}, status ${status}, got ${result}, expected ${expected}`);
    checks++;
}
if (!checks || checks !== source.split("pub fn test_").length - 1) throw Error("incomplete replay");
console.log(checks);
const status = x.laser_plan_semantics_replay(slot);
const failed = new DataView(x.memory.buffer).getUint32(slot, true);
if (status || failed) throw Error(`Wasm replay status ${status}, first failing case ${failed}`);
