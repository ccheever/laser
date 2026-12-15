const fs = require('node:fs')
const e = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = e.__heap_base.value
e.memory.grow(1)
for (const name of ['test_ja_guard_edges','test_ja_base_edges','test_ja_continuation_contract']) {
  const status = e['laser_'+name](ptr)
  if (status || new Uint8Array(e.memory.buffer)[ptr] !== 1) throw Error(name+' failed, status '+status)
}
