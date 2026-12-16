// wasm32 pointers name two-word slice descriptors. Keep loans disjoint.
const fs = require("node:fs"), assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const p = w.memory.grow(1) * 65536, mem = Buffer.from(w.memory.buffer);
const lines = fs.readFileSync(process.argv[3], "utf8").trimEnd().split("\n");
function call(kind, code, a, b, text, capacity) {
  mem.writeUInt32LE(p+32,p); mem.writeUInt32LE(text.length,p+4);
  mem.writeUInt32LE(p+4096,p+8); mem.writeUInt32LE(capacity,p+12);
  text.copy(mem,p+32);
  mem.fill(0xd7,p+4096,p+4096+capacity+1);
  assert.equal(w.laser_gv_native_render(kind, code, a, b, p, p+8, p+16),0);
  assert.equal(mem[p+4096+capacity],0xd7);
  return mem.readBigUInt64LE(p+16);
}
for (const line of lines) {
  const [kind,code,a,b,hex,lost,data] = line.slice(0,-1).split("\t");
  const text = Buffer.from(hex,"hex"), expected = Buffer.from(data,"hex");
  const got = call(+kind,+code,+a,+b,text,Math.max(384,text.length));
  assert.equal(got,(BigInt(lost)+2n)*4294967296n+BigInt(expected.length));
  assert.deepEqual(mem.subarray(p+4096,p+4096+expected.length),expected);
}
for (const [kind,a,n] of [[2,0,383],[3,0,1],[7,40,384],[8,0,384]]) {
  assert.equal(call(kind,0,a,0,Buffer.from("xy"),n),0n);
}
console.log(lines.length);
