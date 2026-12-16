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
let invalidLoans = 0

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
    const refuses = status => {
        assert.equal(status, 4)
        invalidLoans++
    }
    const batch = at + 128
    const out = at + 192
    for (const [jobs, ready, count] of [[7,8,0], [8,7,0], [8,8,8]]) {
        words[batch/4] = count
        refuses(api.laser_gm_resources_enqueue(batch,slice(1,jobs),slice(2,ready),1,2,0,0,out))
    }
    words[batch/4] = 2
    for (const [jobs,ready,state] of [[1,2,6],[2,1,6],[2,2,5],[2,2,7]]) {
        refuses(api.laser_gm_resources_begin(batch,slice(1,jobs),slice(2,ready),1,slice(3,state),out))
    }
    for (const [tag,shader,layout,size] of [[14,32,32,416],[1,31,32,416],
        [1,32,31,416],[1,32,32,415],[1,33,32,416],[1,32,33,416]]) {
        refuses(api.laser_gm_resources_reason(tag,slice(1,shader),slice(2,layout),slice(3,size),out))
    }
    for (const n of [0,2]) {
        refuses(api.laser_gm_resources_width(0n,slice(1,n),out))
        refuses(api.laser_gm_resources_admit(0,0,0n,slice(1,1),slice(2,n),out))
        refuses(api.laser_gm_resources_admit(0,0,0n,slice(1,n),slice(2,1),out))
    }
    for (const [keys,shader,layout] of [[63,32,32],[64,31,32],[64,32,31]]) {
        refuses(api.laser_gm_resources_choose(batch,slice(1,keys),slice(2,shader),slice(3,layout),1,out))
    }
    refuses(api.laser_gm_resources_probe(batch,0,0,0,0,1n,2n,slice(1,1),slice(2,2),out))
    for (const n of [5,7]) {
        refuses(api.laser_gm_resources_reply(slice(1,n),0,1,at+256,at+512,at+768,out))
    }
    for (const [size,tag] of [[103,0],[105,0],[104,4]]) {
        refuses(api.laser_gm_resources_digest(slice(1,size),tag,0n,0,0n,out))
    }
    for (const [phase,seal,name,targets,capacity] of [
        [3,32,0,0,2082], [0,31,0,0,2082], [0,32,1025,0,2082],
        [2,32,0,17,2082], [0,32,0,0,2081],
    ]) {
        refuses(api.laser_gm_resources_key_part(phase,1,1,0,slice(1,seal),slice(2,name),
            1n,0,0n,slice(3,targets),slice(4,capacity),out))
    }
}
console.log(JSON.stringify({passed: names.length, invalidLoans}))
