// ABI check only. The live schema-change test needs an iOS simulator.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(mod, {}).exports;
const address = api.memory.grow(1) * 65536;
const view = new DataView(api.memory.buffer);
let checks = 0;
for (const [open, words] of [
  [1, ["open", "ios", "/"]],
  [0, ["wait", "ios", "--state", 'row.last == "last-value"', "--within", "0"]],
]) {
  const expected = Buffer.from(words.join("\0") + "\0");
  const actual = Buffer.from(api.memory.buffer, address + 16, expected.length);
  for (const capacity of [expected.length - 1, expected.length]) {
    actual.fill(0xcc);
    view.setUint32(address, address + 16, true);
    view.setUint32(address + 4, capacity, true);
    view.setUint32(address + 8, 0xffffffff, true);
    assert.equal(api.laser_ses_wait_ios_probe(open, address, address + 8), 0);
    const fits = capacity === expected.length;
    assert.equal(view.getUint32(address + 8, true), fits ? expected.length : 0);
    assert.deepEqual(actual, fits ? expected : Buffer.alloc(expected.length, 0xcc));
    checks++;
  }
}
console.log(checks);
