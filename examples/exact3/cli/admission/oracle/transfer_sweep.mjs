import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('batch.wasm'))
const p=k.memory.grow(1)*65536
const status=k['laser_xcli_fault_'+process.argv[2]](p)
if (status !== 0) process.exit(2)
process.exit(new Uint8Array(k.memory.buffer)[p]===1 ? 0 : 1)
