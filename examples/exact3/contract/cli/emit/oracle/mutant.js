// Replay the joined K tests in a fresh instance for each kmutate trial.
const fs = require('node:fs');
const moduleBytes = fs.readFileSync('trial.wasm');
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const result = e.memory.grow(1) * 65536;
const status = e.laser_cli_emit_trials(result);
const failed = new DataView(e.memory.buffer).getUint32(result, true);
if (status || failed) throw Error(`K status ${status}, failing test ${failed}`);
