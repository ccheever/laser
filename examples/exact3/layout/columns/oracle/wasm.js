const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = w.memory.grow(1) * 65536
const output = new DataView(w.memory.buffer)
if (w.laser_test_lc_admit(ptr) || output.getUint8(ptr) !== 1) throw Error("admission")
if (w.laser_lc_count(6400, 64, 1280, 1, 0, ptr) || output.getUint32(ptr, true) !== 4)
    throw Error("fit")
if (w.laser_lc_gap_sum(2, 0, 3712, 25n, 0n, 3248n, 0, ptr) ||
    output.getUint32(ptr, true) !== 6448) throw Error("gap")
if (w.laser_test_lc_pushed_before_resume(ptr) || output.getUint8(ptr) !== 1) throw Error("pushed crossing")
console.log("Wasm admission, count, gap and pushed crossing passed")
