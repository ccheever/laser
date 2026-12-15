import { readFileSync } from 'node:fs'
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]), {})
const { memory, laser_web_transaction_run } = instance.exports
const offset = memory.grow(1) * 65536
const status = laser_web_transaction_run(offset)
const failed = new DataView(memory.buffer).getUint32(offset, true)
console.log(JSON.stringify({status,failed}))
if (status || failed) process.exitCode = 1
