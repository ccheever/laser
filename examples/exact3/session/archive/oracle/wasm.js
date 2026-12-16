const fs = require("node:fs");
const assert = require("node:assert/strict");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(mod).exports;
const out = api.memory.grow(1) * 65536;
// An arena can grow memory during a test and detach all existing views.
const result = () => new Uint8Array(api.memory.buffer, out, 1);
const tests = Object.keys(api).filter(s => s.startsWith("laser_test_ses_archive_"));
for (const name of tests) {
    result()[0] = 0;
    assert.equal(api[name](out), 0, name);
    assert.equal(result()[0], 1, name);
}
assert(tests.length > 0);
console.log(tests.length);
