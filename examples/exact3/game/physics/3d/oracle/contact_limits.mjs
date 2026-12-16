import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("limits.wasm"));
const address=w.memory.grow(1)*65536;
const limit=536870911;
for (let mode=0; mode<4; mode++) {
    for (const variant of ["control","strict","lower","higher"]) {
        const probe=w["laser_p3_budget_"+variant];
        for (const n of [0,limit-1,limit,limit+1]) {
            new Uint32Array(w.memory.buffer,address,1)[0]=0xffffffff;
            // On the ordinary path p3_scratch_create enforces the
            // same limit even if its caller accepts a larger value.
            const accepted=limit+Number((mode===1 || mode===2) && variant==="higher")
                -Number(variant==="strict" || variant==="lower");
            const status=probe(mode,n,address);
            const output=new Uint32Array(w.memory.buffer,address,1)[0];
            const name=[mode,variant,n].join("/");
            assert.equal(status,n>accepted ? 4 : 0,name);
            assert.equal(output,n>accepted ? 0xffffffff : 0,name);
        }
    }
}

// One end stays empty. Tag failures must precede any table lookup.
for (const variant of ["control","either","left","right"]) {
    const probe=w["laser_p3_budget_"+variant];
    for (const mode of [4,5]) {
        for (const n of [4,5]) {
            const lifted=variant==="either" || variant===(mode===4 ? "left" : "right");
            const reject=n===5 && !lifted;
            new Uint32Array(w.memory.buffer,address,1)[0]=0xffffffff;
            assert.equal(probe(mode,n,address),reject ? 4 : 0);
            assert.equal(new Uint32Array(w.memory.buffer,address,1)[0],reject ? 0xffffffff : 0);
        }
    }
}
// A rejected mesh ordinal keeps the untouched positive-zero normal.
for (const variant of ["control","finish"]) {
    const probe=w["laser_p3_budget_"+variant];
    for (const n of [0,limit]) {
        assert.equal(probe(6,n,address),0);
        assert.equal(new Uint32Array(w.memory.buffer,address,1)[0],variant==="finish" ? 129 : 0);
    }
}
