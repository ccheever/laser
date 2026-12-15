const fs = require("node:fs");
const m = new WebAssembly.Module(fs.readFileSync("logic.wasm"));
const {exports: k} = new WebAssembly.Instance(m);
k.memory.grow(4);
const buf = new Uint8Array(k.memory.buffer);
const view = new DataView(buf.buffer);
function loan(at, start, bytes, width = 1) {
  buf.set(bytes, start);
  view.setUint32(at, start, true);
  view.setUint32(at+4, bytes.length/width, true);
  return at;
}
let checked = 0;
for (const row of fs.readFileSync("vectors.txt","utf8").trim().split("\n")) {
  const [,kind,mode,f,b,wire,err] = row.split(" ");
  if (kind === "A" || kind === "R" || [f,b,wire].some(x => x.startsWith("@"))) continue;
  const keys = loan(100000,110000,Buffer.from(f,"hex"),8);
  const bytes = loan(100008,130000,Buffer.from(b,"hex"));
  const expected = Buffer.from(wire,"hex");
  const input = loan(100016,140000,expected);
  const ret = 100040;
  const encoding = kind === "E";
  const dst = loan(100024,160000,new Uint8Array(16384),encoding?1:8);
  const status = encoding ? k.laser_labi_encode(+mode,keys,bytes,dst,ret)
      : k.laser_labi_decode(+mode,input,keys,bytes,dst,ret);
  const refused = view.getUint32(ret+4,true)!==0;
  if (status || refused !== (err!=="-")) throw Error(row.slice(0,125));
  if (encoding && !refused) {
    const n = view.getUint32(ret,true);
    if (!expected.equals(buf.subarray(160000,160000+n))) throw Error(row.slice(0,125));
  }
  checked++;
}
console.log(checked);
