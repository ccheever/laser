// Exercise the public Wasm bindings with the same one-pixel source as
// the Rust audit vectors. Arenas can grow memory, so renew views on use.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.env.S + "/engine.wasm"));
const m = new WebAssembly.Instance(wasm).exports;
const base = m.memory.grow(1) * 65536;
const view = () => new DataView(m.memory.buffer);
const set = (p, n) => view().setUint32(p, n, true);
const h = base, name = h + 8, data = h + 16, empty = h + 24, out = h + 32;
const store = base + 512;
const word = i => Number(view().getBigUint64(store + i * 8, true));
function call(fn, ...args) {
    assert.equal(m["laser_cp_" + fn](...args, out), 0, fn);
    return view().getUint32(out, true);
}
set(h, store);
set(h + 4, 1024);
set(name, base + 48);
set(name + 4, 1);
view().setUint8(base + 48, 115);
const input = base + 64;
set(data, input);
set(input, 0x44324345);
set(input + 4, 1);
function record(at, op, operands) {
    set(at, op);
    set(at + 4, operands.length);
    for (const x of operands) {
        at += 8;
        view().setFloat64(at, x, true);
    }
    return at + 8;
}
const draw = record(input + 8, 70, [7,115]);
const cases = [
    [1,1,Number.MIN_VALUE,4,2,7],
    [1,1,4,1e-46,6,3],
    [1e60,1,4,4,2,7],
    [1,1e60,4,4,6,3],
    [1,1,1e-30,4,2,7],
];
let tested = 0;
for (const [sw,sh,dw,dh,r,b] of cases) {
    const end = record(draw, 71, [7,0,0,sw,sh,2,3,dw,dh]);
    set(data + 4, end - input);
    for (const credit of [5,4]) {
        assert.equal(call("new",h,8,8,0),0);
        assert.equal(call("add_image",h,name,1,1,1n,0),0);
        assert.equal(call("begin",h),0);
        view().setBigUint64(store + 11 * 8, BigInt(credit), true);
        assert.equal(call("translate",h,data,empty),credit === 5 ? 0 : 63);
        if (credit === 5) {
            assert.equal(word(11),0);
            const p = word(85);
            assert.equal(word(p),5);
            for (const [i,[x,y]] of [[2,3],[r,3],[r,b],[2,b]].entries()) {
                assert.equal(word(p + 1 + i*2),i === 0 ? 0 : 1);
                const a = store + (p + 2 + i*2)*8;
                assert.equal(view().getFloat32(a,true),x);
                assert.equal(view().getFloat32(a+4,true),y);
            }
            assert.equal(word(p + 9),5);
        }
        tested++;
    }
}
console.log(tested);
