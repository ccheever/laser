import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'

const {instance} = await WebAssembly.instantiate(readFileSync('probe.wasm'))
const {memory, __heap_base} = instance.exports
const start = __heap_base.value
for (const arg of process.argv.slice(2)) {
    const [kind, count] = arg.split('=')
    const data = readFileSync(kind + '.bin')
    memory.grow(Math.ceil((data.length + 16) / 65536))
    const words = new Uint32Array(memory.buffer, start, 4)
    words.set([start + 16, data.length, 0xffffffff, 0xffffffff])
    new Uint8Array(memory.buffer, start + 16, data.length).set(data)
    const status = instance.exports['laser_fx_replay_' + kind](start, Number(count), start + 8)
    assert.equal(status, 0, kind + ' trap')
    assert.equal(words[2], 0, kind + ' mismatch')
    console.log(kind, count, 'Wasm vectors passed')
}
