import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const module = await WebAssembly.compile(readFileSync(process.env.SH_WASM ?? "suite.wasm"))
for (const name of process.argv.slice(2)) {
  // A trap in one test must not hide the result of any later export.
  try {
    const {exports:e} = await WebAssembly.instantiate(module)
    const b = new Uint8Array(e.memory.buffer)
    b[64]=0
    assert.equal(e[name](64),0,name)
    assert.equal(b[64],1,name)
    console.log("wasm passed",name)
  } catch (error) {
    console.error("wasm failed",name,error)
    process.exitCode=1
  }
}
if (!process.env.SH_WASM) {
  const {exports:e} = await WebAssembly.instantiate(module)
  for (const [words,bytes,status] of [[4,4,0],[5,4,4],[4,5,4]]) {
    assert.equal(e.laser_probe_sh_publish(words,bytes,64),status,`loan ${words},${bytes}`)
    if (!status) assert.equal(new DataView(e.memory.buffer).getUint32(64,true),3)
    console.log("checked loan",words,bytes,status)
  }
}
