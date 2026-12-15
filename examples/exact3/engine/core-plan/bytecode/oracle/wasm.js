const fs = require('node:fs')
const binary = fs.readFileSync(process.argv[2])
const instance = new WebAssembly.Instance(new WebAssembly.Module(binary))
const wasm = instance.exports
const failures = []
let tested = 0
// Use a fresh page so the output word cannot overlap the test constants.
const addr = wasm.memory.grow(1) * 65536
for (const [name, fn] of Object.entries(wasm)) {
  if (!/^(laser_)?test_cp_bytecode_/.test(name)) continue
  const status = fn(addr)
  const view = new DataView(wasm.memory.buffer)
  const value = name.includes('_plan_') ? view.getUint32(addr, true) : view.getUint8(addr)
  if (status || value !== (name.includes('_plan_') ? 0 : 1)) failures.push([name, status, value])
  tested++
}
console.log(tested - failures.length + '/' + tested + ' passed', failures)
if (failures.length || tested !== Number(process.argv[3])) process.exitCode = 1
