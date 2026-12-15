import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:e}} = await WebAssembly.instantiate(readFileSync(process.env.SH_WASM ?? "suite.wasm"))
for (const name of process.argv.slice(2)) {
  const b = new Uint8Array(e.memory.buffer)
  b[64]=0
  assert.equal(e[name](64),0,name)
  assert.equal(b[64],1,name)
  console.log("wasm passed",name)
}
