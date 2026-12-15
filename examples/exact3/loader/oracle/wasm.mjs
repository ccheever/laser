import fs from 'node:fs'
const { instance } = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]))
let n = 0
for (const [name, fn] of Object.entries(instance.exports)) {
  if (!name.startsWith('laser_test_')) continue
  const p = Number(instance.exports.__heap_base.value)
  instance.exports.memory.grow(1)
  if (fn(p) || new Uint8Array(instance.exports.memory.buffer)[p] !== 1) throw Error(name)
  n++
}
if (!n) throw Error('missing test exports')
console.log(n)
