import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const out=k.memory.buffer.byteLength
k.memory.grow(1)
assert.equal(k.laser_web_routing_private(out),0)
assert.equal(Buffer.from(k.memory.buffer).readUInt32LE(out),0)
