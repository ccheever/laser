import { readFileSync } from 'node:fs'
const {instance} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const ptr = api.memory.buffer.byteLength
api.memory.grow(1)
const flag = new Uint8Array(api.memory.buffer, ptr, 1)
const cases = Object.keys(api).filter(name => name.startsWith("laser_test_ab_"))
for (const name of cases) {
  flag[0] = 0
  if (api[name](ptr) || flag[0] !== 1) throw Error(name)
}
console.log(cases.length)
