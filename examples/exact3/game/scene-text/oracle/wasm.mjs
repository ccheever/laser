import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync("st.wasm"));
const start = k.__heap_base.value;
k.memory.grow(2);
const view = Buffer.from(k.memory.buffer);
const input=start+24, output=input+65536;
const answers=createHash("sha256");
let total=0;
for(const row of readFileSync(new URL("paths.hex", import.meta.url),"utf8").trim().split("\n")) {
  const bytes=Buffer.from(row,"hex"), n=bytes.readUInt32LE(), length=bytes.readInt32LE(4);
  assert(n<65536);
  bytes.copy(view,input,8,8+n);
  for(const [i,x] of [input,n,output,n].entries()) view.writeUInt32LE(x,start+4*i);
  assert.equal(k.laser_st_canonical_path(start,start+8,start+16),0);
  assert.equal(view.readBigInt64LE(start+16),BigInt(length));
  if(length>=0) assert.deepEqual(view.subarray(output,output+length),bytes.subarray(8+n));
  // Rebuild each vector with the actual length and bytes returned by Wasm.
  answers.update(bytes.subarray(0,4));
  answers.update(view.subarray(start+16,start+20));
  answers.update(bytes.subarray(8,8+n));
  if(length>=0) answers.update(view.subarray(output,output+length));
  total++;
}
console.log(JSON.stringify({total,answers_sha256:answers.digest("hex")}));
