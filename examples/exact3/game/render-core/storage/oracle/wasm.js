const fs = require("node:fs");
const moduleBytes = fs.readFileSync("tests.wasm");
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes));
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_rc_"));
if (!tests.length) throw Error("no replay exports");
const result = api.memory.grow(1) * 65536;
for (const name of tests) {
  const status = api[name](result);
  if (status || new Uint8Array(api.memory.buffer)[result] !== 1) {
    throw Error(name + " failed with status " + status);
  }
  new Uint8Array(api.memory.buffer)[result] = 0;
}
console.log(tests.length);
// More than 4 KiB of record scratch exceeds the local K array budget.
// Pass two 513-row loans through the actual Wasm ABI.
if (api.laser_rc_order_rows) {
  const p = api.memory.grow(1)*65536;
  const mem = new DataView(api.memory.buffer);
  for (const [at, start] of [[p, p+64], [p+8, p+32768]]) {
    mem.setUint32(at, start, true);
    mem.setUint32(at+4, 513, true);
  }
  function checkRows(n, m, op, slot, expected) {
    const status = api.laser_rc_order_rows(p,p+8,n,m,op,slot,p+16,p+48);
    if (status || mem.getBigUint64(p+48,true) !== expected)
      throw Error("laser_test_rc_order_rows failed with status "+status);
  }
  checkRows(512,0,3,511,0xffffffffffffffffn);
  checkRows(513,0,7,512,0xffffffffffffffffn);
  checkRows(512,0,7,511,511n<<32n);
  checkRows(0,512,9,0,512n<<32n);
  checkRows(256,256,9,0,512n<<32n);
  checkRows(256,257,9,0,0xffffffffffffffffn);
}
// Probe the last legal chunk directory without placing 8 MiB on a K
// test stack. The descriptor is the wasm32 (pointer, length) loan.
if (process.argv[2] === "subset" && !api.laser_rc_chunks_take) process.exit(0);
const maximum=8388607;
const heap=api.memory.grow(129)*65536;
const view=new DataView(api.memory.buffer);
view.setUint32(heap,heap+64,true);
view.setUint32(heap+4,maximum,true);
const status=api.laser_rc_chunks_take(heap,maximum,heap+16);
if(status || view.getBigUint64(heap+16,true)!==(BigInt(maximum)<<32n) ||
    view.getUint8(heap+64)!==1) throw Error("last directory cannot reuse chunk zero");
