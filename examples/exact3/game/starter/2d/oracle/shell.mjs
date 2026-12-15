import fs from "node:fs";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
function trace(arm) {
  const {exports:k}=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(arm+".wasm")));
  const s=k.session_new(1,0n);
  assert.ok(s);
  const p=k.allocate(s,10);
  // Canonical Args(false,4) followed by a little-endian u64 seed.
  new Uint8Array(k.memory.buffer,p,10).set([0,4,1,0,0,0,0,0,0,0]);
  assert.equal(k.make(s),0);
  assert.equal(k.attach(s,0,640,360,1),0);
  const stages=[];
  for(const ticks of [0n,1n,59n]){
    assert.equal(k.advance(s,ticks),0);
    const digest=()=>createHash("sha256").update(new Uint8Array(k.memory.buffer,k.output(s),k.output_len(s))).digest("hex");
    assert.equal(k.hash(s),0);
    const hash=digest();
    assert.equal(k.frame(s,0,1),0);
    assert.ok(k.output_len(s)>0);
    stages.push({tick:String(k.next_tick(s)),hash,frame:digest()});
  }
  k.session_free(s);
  return stages;
}
const reference=trace("reference");
assert.deepEqual(trace("candidate"),reference);
console.log(JSON.stringify(reference));
