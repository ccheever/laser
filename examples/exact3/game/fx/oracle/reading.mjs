import {readFileSync as read} from 'node:fs';
import {reading} from '../examples/reading_wasm.mjs';
const fx=await reading(read('fx.wasm'));
for (const n of [0,1,24,2880,16384]) {
    const value=n?fx.fx_frame(n):fx.fx_digest();
    console.log(value.toString(16).padStart(16,'0'));
}
