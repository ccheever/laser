// Read the byte slice and expected predicate result from the Rust replay.
const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync("narrow.wasm"));
const x = new WebAssembly.Instance(mod).exports;
const address = x.__heap_base.value;
x.memory.grow(1);
const view = new DataView(x.memory.buffer);
let checks = 0;
function check(name, escaped, expected) {
    const bytes = Uint8Array.from(escaped.match(/../g) ?? [], h => parseInt(h,16));
    view.setUint32(address, address+16, true);
    view.setUint32(address+4, bytes.length, true);
    view.setUint32(address+8, 0, true);
    new Uint8Array(x.memory.buffer,address+16,bytes.length).set(bytes);
    if (x["laser_"+name](address,address+8)!==0 || view.getUint32(address+8,true)!==expected)
        throw new Error(name+" "+escaped);
    checks++;
}
const hex = s => s.replaceAll("\\x","");
const number = s => s==="true" ? 1 : s==="false" ? 0 : Number(s);
const paths = fs.readFileSync("pathstest.lsrk","utf8");
for (const [,s,want] of paths.matchAll(/plan_is_portable_asset_path\(b"([^"]*)"\)==(true|false)/g))
    check("plan_is_portable_asset_path",hex(s),number(want));
const words = fs.readFileSync("wordstest.lsrk","utf8");
for (const [,s,expr] of words.matchAll(/let w=b"([^"]*)"\n\s+return (.+)/g))
    for (const [,name,want] of expr.matchAll(/(plan_\w+)\(w\)==(\w+)/g))
        check(name,hex(s),number(want));
console.log(checks);

// An arena allocation in Wasm used to fail during translation.
const probe = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("arena.wasm"))).exports;
const slot = probe.__heap_base.value;
probe.memory.grow(1);
for (const value of [7, 0xffffffff]) {
    if (probe.laser_plan_probe(value, slot) !== 0 ||
        new DataView(probe.memory.buffer).getUint32(slot, true) !== value)
        throw new Error("arena round trip");
}
