const fs = require("node:fs");
const assert = require("node:assert/strict");
const [path, suite] = process.argv.slice(2);
const program = new WebAssembly.Module(fs.readFileSync(path));
assert.deepEqual(WebAssembly.Module.imports(program), []);
const api = new WebAssembly.Instance(program).exports;
const address = api.memory.grow(1) * 65536;
const tests = Object.keys(api).filter(name =>
    name === "laser_plan_probe" || name.startsWith("laser_test_plan_")
);
assert.ok(tests.length, suite);
for (const name of tests) {
    // An allocating call can grow memory and invalidate every prior view.
    new Uint8Array(api.memory.buffer)[address] = 0;
    assert.equal(api[name](address), 0, name);
    assert.equal(new Uint8Array(api.memory.buffer)[address], 1, name);
}
console.log("Wasm", suite, "matched", tests.length);
