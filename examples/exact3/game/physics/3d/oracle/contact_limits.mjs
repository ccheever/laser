import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("limits.wasm"));
const address=w.memory.grow(1)*65536;
const limit=536870911;
for (let mode=0; mode<3; mode++) {
    for (const variant of ["control","strict","lower","higher"]) {
        const probe=w["laser_p3_budget_"+variant];
        for (const n of [0,limit-1,limit,limit+1]) {
            new Uint32Array(w.memory.buffer,address,1)[0]=0xffffffff;
            // On the ordinary path p3_scratch_create enforces the
            // same limit even if its caller accepts a larger value.
            const accepted=limit+Number(mode!==0 && variant==="higher")
                -Number(variant==="strict" || variant==="lower");
            const status=probe(mode,n,address);
            const output=new Uint32Array(w.memory.buffer,address,1)[0];
            const name=[mode,variant,n].join("/");
            assert.equal(status,n>accepted ? 4 : 0,name);
            assert.equal(output,n>accepted ? 0xffffffff : 0,name);
        }
    }
}
