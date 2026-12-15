import {readFileSync} from 'node:fs'
const {instance} = await WebAssembly.instantiate(readFileSync('world.wasm'))
const {memory} = instance.exports
const result = memory.grow(1) * 65536
const bytes = new Uint8Array(memory.buffer)
let count = 0
for (const [name,fn] of Object.entries(instance.exports)) {
  if (!name.startsWith('laser_test_aw_')) continue
  bytes[result] = 0
  const status = fn(result)
  if (status !== 0 || bytes[result] !== 1) throw Error(name+' failed, status '+status)
  count++
}
if (count !== Number(process.argv[2]) || !count) throw Error('missing tests')
console.log(count+' Wasm tests passed')
