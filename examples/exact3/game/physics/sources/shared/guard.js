// A zero-length loan must violate the public contract before an indexed write.
const fs = require('fs')
const assert = require('node:assert/strict')
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('guard.wasm'))).exports
const dst = k.memory.grow(1) * 65536
const words = new Uint32Array(k.memory.buffer, dst)
words.set([dst+64,0])
words[16] = 73
assert.equal(k.laser_ps_saved_guard(dst,dst+32), 4)
assert.equal(words[16], 73)
words[1] = 1
assert.equal(k.laser_ps_saved_guard(dst,dst+32), 0)
assert.equal(words[8], 0)
assert.equal(words[16], 5)
assert.equal(words[17], 0)
