import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const module = await WebAssembly.compile(readFileSync(process.argv[2]))
const prefix = 'laser_test_ks_fault_'
const names = WebAssembly.Module.exports(module).map(e => e.name).filter(n => n.startsWith(prefix))
const verdicts = {}
for (const name of names) {
  const { exports: k } = await WebAssembly.instantiate(module)
  k.memory.grow(1)
  const base = Number(k.__heap_base.value)
  const code = k[name](base)
  const value = new Uint8Array(k.memory.buffer)[base]
  assert([0, 1].includes(value))
  verdicts[name.slice(prefix.length)] = code ? 'trap '+code : value ? 'pass' : 'mismatch'
}
console.log(JSON.stringify(verdicts))
