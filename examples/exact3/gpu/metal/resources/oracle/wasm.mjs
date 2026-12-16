import { readFileSync } from "node:fs"
import assert from "node:assert/strict"

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const at = Number(api.__heap_base.value)
if (api.memory.buffer.byteLength <= at) api.memory.grow(1)
const names = Object.keys(api).filter(k => k.startsWith("laser_test_gm_resources_"))
assert.equal(names.length, Number(process.argv[3]))
for (const name of names) {
    new Uint8Array(api.memory.buffer)[at] = 2
    assert.equal(api[name](at), 0, name)
    assert.equal(new Uint8Array(api.memory.buffer)[at], 1, name)
}
console.log(JSON.stringify({passed: names.length}))

// The ABI returns ContractViolation (4) for an invalid loan, before
// dereferencing it. Keep real storage behind every short or long span.
if (api.laser_gm_resources_enqueue) {
    api.memory.grow(1)
    const words = new Uint32Array(api.memory.buffer)
    const slice = (id, len) => {
        const p = at + id * 8
        words[p/4] = at + 256 + id*4096
        words[p/4+1] = len
        return p
    }
    const batch = at + 128
    const out = at + 192
    for (const [jobs, ready, count] of [[7,8,0], [8,7,0], [8,8,8]]) {
        words[batch/4] = count
        assert.equal(api.laser_gm_resources_enqueue(batch,slice(1,jobs),slice(2,ready),1,2,0,0,out),4)
    }
    for (const [size,tag] of [[103,0],[105,0],[104,4]]) {
        assert.equal(api.laser_gm_resources_digest(slice(1,size),tag,0n,0,0n,out),4)
    }
    for (const [phase,seal,name,targets,capacity] of [
        [3,32,0,0,2082], [0,31,0,0,2082], [0,32,1025,0,2082],
        [2,32,0,17,2082], [0,32,0,0,2081],
    ]) {
        assert.equal(api.laser_gm_resources_key_part(phase,1,1,0,slice(1,seal),slice(2,name),
            1n,0,0n,slice(3,targets),slice(4,capacity),out),4)
    }
}
