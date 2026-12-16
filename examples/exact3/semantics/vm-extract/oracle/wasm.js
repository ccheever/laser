const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const data = fs.readFileSync(process.argv[3]);
const base = api.memory.grow(Math.ceil((data.length + 16) / 65536)) * 65536;
const mem = Buffer.from(api.memory.buffer);
mem.writeUInt32LE(base + 16, base);
mem.writeUInt32LE(data.length, base + 4);
mem.writeUInt32LE(0xffffffff, base + 8);
data.copy(mem, base + 16);
assert.equal(api.laser_vm_batch(base, base + 8), 0);
assert.equal(Buffer.from(api.memory.buffer).readUInt32LE(base + 8), 0);
let count = 0;
for (let i = 0; i < data.length; i += 4 + data.readUInt32LE(i)) count++;
console.log(count);
if (process.argv[4] === "private") {
    assert.equal(api.laser_vm_private(base + 8), 0);
    assert.equal(Buffer.from(api.memory.buffer).readUInt32LE(base + 8), 0);
}
if (process.argv[4] === "private") {
    assert.equal(api.laser_test_vm_opcode(base + 8), 0);
    assert.equal(Buffer.from(api.memory.buffer).readUInt32LE(base + 8), 0);
}
