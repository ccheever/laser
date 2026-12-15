import {readFileSync} from "node:fs";
import assert from "node:assert/strict";

const {instance} = await WebAssembly.instantiate(readFileSync("tree.wasm"));
const {memory, laser_gc_tree_next: next, laser_gc_tree_next_back: back} = instance.exports;
const out = memory.grow(1) * 65536;
const result = new BigUint64Array(memory.buffer, out, 3);
const some = new Uint32Array(memory.buffer, out + 24, 1);
const NONE = 0xffffffffffffffffn;
// These Rust cursors name live children alone: the all-ones word is absence.
const bit = (x, i) => (x === NONE ? 0 : 1 << i);
let cases = 0;
for (const line of readFileSync("vectors.txt", "utf8").split("\n")) {
    if (!/^\d/.test(line)) continue;
    const [reverse, a, b, adjacent, ...expected] = line.split(" ").map(BigInt);
    const given = bit(a, 0) | bit(b, 1) | bit(adjacent, 2);
    assert.equal((reverse ? back : next)(a, b, adjacent, given, out), 0);
    assert.deepEqual([...result], expected);
    const [value, front, rest] = expected;
    assert.equal(some[0], bit(front, 0) | bit(rest, 1) | bit(value, 2));
    cases++;
}
console.log(cases);
