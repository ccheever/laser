// Use a fresh instance, as for the positive Wasm replay. The ABI returns
// either a K trap code or the one-based number of the first failed case.
import {readFileSync} from 'node:fs';
const module = new WebAssembly.Module(readFileSync(process.env.S+'/fault.wasm'));
const w = new WebAssembly.Instance(module).exports;
const out = w.memory.grow(1)*65536;
const view = new Uint32Array(w.memory.buffer,out,1);
view[0] = 0xffffffff;
const status = w.laser_run_vectors(out);
console.log(JSON.stringify([status,view[0]]));
