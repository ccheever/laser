// Node 24 supplies the original JSON token so a u64 never passes through f64.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const lines = fs.readFileSync(process.argv[3], "utf8").trimEnd().split("\n");
const p = w.memory.grow(1) * 65536;
for (const line of lines) {
  const [name, before, after, code] = JSON.parse(line, (key, value, ctx) =>
    typeof value === "number" ? BigInt(ctx.source) : value);
  assert(16 + before.length * 8 <= 65536);
  const bytes = Buffer.from(w.memory.buffer);
  bytes.writeUInt32LE(p+16,p);
  bytes.writeUInt32LE(before.length,p+4);
  before.forEach((value,i) => bytes.writeBigUInt64LE(value,p+16+i*8));
  assert.equal(w["laser_"+name](p,p+8),0,name);
  const out = Buffer.from(w.memory.buffer);
  assert.equal(BigInt(out.readUInt32LE(p+8)),code,name);
  after.forEach((value,i) => assert.equal(out.readBigUInt64LE(p+16+i*8),value,name));
}
console.log("joined wasm32",lines.length);
