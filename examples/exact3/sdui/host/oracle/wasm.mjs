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
