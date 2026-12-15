import { readFileSync, writeFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [wasm, input, output, size, index, slots] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(wasm))
const { memory, laser_la_pages_continue, __heap_base } = instance.exports
const start = __heap_base.value
const base = start + 32
const pool = base + 8 * Number(index)
const data = pool + 8 * Number(slots)
const width = 40 * Number(size)
const commands = readFileSync(input)
assert(commands.length && commands.length % 40 === 0 && width > 0)
const need = data + width - memory.buffer.byteLength
if (need > 0) memory.grow(Math.ceil(need / 65536))
const args = new Uint32Array(memory.buffer, start, 7)
const state = new Uint8Array(memory.buffer, base, data - base)
const bytes = new Uint8Array(memory.buffer, data, width)
state.fill(0)
const checkpoints = [Buffer.from(state)]
for (let i = 0; i < commands.length; i += width) {
  const part = commands.subarray(i, i + width)
  bytes.set(part)
  args.set([base, Number(index), pool, Number(slots), data, part.length, 0xffffffff])
  assert.equal(laser_la_pages_continue(start, start + 8, start + 16, start + 24), 0)
  assert.equal(args[6], 0, 'page batch at ' + i / 40 + ' failed at ' + args[6])
  checkpoints.push(Buffer.from(state))
}
writeFileSync(output, Buffer.concat(checkpoints))
