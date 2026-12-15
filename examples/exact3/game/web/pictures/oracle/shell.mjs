import fs from "node:fs";
import assert from "node:assert/strict";
function trace(arm) {
  const {exports:k}=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(arm+".wasm")));
  const s=k.session_new(1,0n);
  assert.ok(s);
  const calls=[];
  const input=()=>new Uint8Array(k.memory.buffer,k.allocate(s,3),3).set([7,8,9]);
  for(const name of ["shelve","record","absent","upload"]) {
    input();
    const status=name==="record"?k.record(s,5n):k[name](s);
    assert.equal(status,1);
    calls.push([name,status,Buffer.from(k.memory.buffer,k.message(s),k.message_len(s)).toString("hex")]);
  }
  const result={facts:String(k.pictures_facts(s)),arrived:k.arrived(s),calls};
  k.session_free(s);
  return result;
}
const reference=trace("reference");
assert.deepEqual(trace("candidate"),reference);
console.log(JSON.stringify(reference));
