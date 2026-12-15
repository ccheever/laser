import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance} = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]))
const k = instance.exports
const p = k.__heap_base.value
k.memory.grow(1)
const ram = Buffer.from(k.memory.buffer)
const rows = fs.readFileSync('oracle/roster.tsv','utf8').trim().split('\n')
for (const row of rows) {
  const [f, , tag, refuses] = row.split('\t')
  assert.equal(k.laser_web_call_check(+f,p), 0)
  assert.equal(ram.readUInt32LE(p), +tag)
  assert.equal(k.laser_web_call_can_refuse(+f,p), 0)
  assert.equal(ram[p], +refuses)
}
console.log(rows.length)
