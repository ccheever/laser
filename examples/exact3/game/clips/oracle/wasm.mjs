import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('suite.wasm'))
const k = instance.exports
const dst = k.__heap_base.value
assert.ok(dst >= 1048576, "expected a one MiB replay stack")
k.memory.grow(1)
for (const name of process.argv.slice(2)) {
  const memory = new Uint8Array(k.memory.buffer)
  memory[dst] = 0
  assert.equal(k[name](dst), 0, name)
  assert.equal(memory[dst], 1, name)
}

// Invoke the public entry with dynamic arguments as well as the K test cases.
// Pair each result with the unmodified Rust example's recorded digest.
if (process.argv.includes("laser_test_gcx_model_0")) {
  const row = readFileSync(new URL("./vectors.txt", import.meta.url), "utf8")
    .split("\n").find(line => line.startsWith("indexed "))
  const data = Buffer.from(row.split(" ")[2], "hex")
  const indexed_frames = (frames, characters, blended) => {
    assert.equal(k.laser_gcx_indexed_frames(frames, characters, blended, dst), 0)
    return new DataView(k.memory.buffer).getBigUint64(dst, true)
  }
  let at = 0
  let count = 0
  while (at < data.length) {
    const frames = data.readUInt32LE(at)
    const characters = data.readUInt32LE(at + 4)
    const blended = data.readUInt32LE(at + 8)
    assert.equal(indexed_frames(frames, characters, blended), data.readBigUInt64LE(at + 12))
    at += 20 + frames * characters * 264
    count++
  }
  assert.equal(at, data.length)
  assert.equal(count, 5)
}
