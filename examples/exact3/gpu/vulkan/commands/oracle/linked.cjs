const fs = require("node:fs"), assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const lines = fs.readFileSync(process.argv[3],"utf8").trimEnd().split("\n");
const p = w.memory.grow(2)*65536;
for (const [i,line] of lines.entries()) {
  const [name,code,size,...words] = line.split(" ");
  const n = Number(size);
  assert.equal(2*n,words.length);
  assert.ok(24+8*n < 2*65536);
  const bytes = Buffer.from(w.memory.buffer);
  bytes.writeUInt32LE(p+16,p);
  bytes.writeUInt32LE(n,p+4);
  bytes.writeUInt32LE(0xffffffff,p+8);
  bytes.writeUInt32LE(0xbadbeef,p+12);
  for (let j=0;j<n;j++) bytes.writeBigUInt64LE(BigInt(words[j]),p+16+j*8);
  bytes.writeUInt32LE(0xcafef00d,p+16+n*8);
  assert.equal(w["laser_"+name](p,p+8),0,name);
  const out = Buffer.from(w.memory.buffer);
  assert.equal(out.readUInt32LE(p+8),Number(code),name);
  assert.equal(out.readUInt32LE(p+12),0xbadbeef);
  assert.equal(out.readUInt32LE(p+16+n*8),0xcafef00d);
  for (let j=0;j<n;j++) assert.equal(out.readBigUInt64LE(p+16+j*8),BigInt(words[n+j]),name+" row "+i+" word "+j);
}
console.log(lines.length);
