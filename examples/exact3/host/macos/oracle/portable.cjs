const fs = require('node:fs')
const moduleK = new WebAssembly.Module(fs.readFileSync('portable.wasm'))
const impl = new WebAssembly.Instance(moduleK, {}).exports
const ptr = impl.memory.grow(1) * 65536
let n = 0
for (const name of JSON.parse(fs.readFileSync('cases.json'))) {
  const fn = impl['laser_' + name] || impl[name]
  if (!fn) throw Error('missing ' + name + ' in ' + Object.keys(impl).slice(0, 6))
  try {
    new Uint8Array(impl.memory.buffer)[ptr] = 0
    if (fn(ptr) !== 0 || new Uint8Array(impl.memory.buffer)[ptr] !== 1) throw Error('wrong result')
    n++
  } catch (error) {
    throw Error(name + ' ' + error)
  }
}
console.log(n)
