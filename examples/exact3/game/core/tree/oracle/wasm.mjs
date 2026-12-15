import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const {instance} = await WebAssembly.instantiate(readFileSync("tree.wasm"));
const {memory, laser_gc_tree_next: next, laser_gc_tree_next_back: back} = instance.exports;
const out = memory.grow(1) * 65536;
const result = new BigUint64Array(memory.buffer, out, 3);
let cases = 0;
for (const line of readFileSync("vectors.txt", "utf8").split("\n")) {
    if (!/^\d/.test(line)) continue;
    const [reverse, a, b, adjacent, ...expected] = line.split(" ").map(BigInt);
    assert.equal((reverse ? back : next)(a, b, adjacent, out), 0);
    assert.deepEqual([...result], expected);
    cases++;
}
console.log(cases);
