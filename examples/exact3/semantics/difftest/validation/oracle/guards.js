const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const { strict: assert } = require("node:assert");
function accepted(words, size) {
    const api = new WebAssembly.Instance(mod).exports;
    const ptr = api.memory.grow(1) * 65536;
    try {
        return api.laser_dt_lower_guard(words, size, ptr) === 0;
    } catch (e) {
        if (e instanceof WebAssembly.RuntimeError) return false;
        throw e;
    }
}
assert(accepted(8, 8));
assert(!accepted(7, 8));
console.log("short job");
assert(!accepted(8, 7));
console.log("short output");
