// node 04-wasm-stack-driver.js $OUT/stack.wasm -> prints the stack bounds, the status of laser_sf_probe(0) and how many bytes below the stack it changed.
const x = new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync(process.argv[2]))).exports;
const mem = new Uint8Array(x.memory.buffer);
const low = x.__stack_low.value;
console.log("stack_low", low, "stack_high", x.__stack_high.value);
mem.fill(128, 0, low);
const status = x.laser_sf_probe(0, x.__heap_base.value);
console.log("status", status, "result", mem[x.__heap_base.value], "bytes changed below the stack", mem.slice(0, low).filter((b) => b != 128).length);
