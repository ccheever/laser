const fs = require("node:fs");
const bytes = fs.readFileSync(process.argv[2]);
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
const slot = w.memory.grow(1) * 65536;
const code = w.laser_gm_vk_suite(slot);
if (code !== 0 || new Uint8Array(w.memory.buffer)[slot] !== 1) {
    throw Error("Wasm failed the retained Vulkan shader tests, status " + code);
}
console.log("Wasm shader suite passed");
