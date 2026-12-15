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
    if (kind === 'geometry' && instance.exports.laser_fx_physical) {
        assert.equal(instance.exports.laser_fx_physical(2, 0, start), 4, 'physical axis precondition')
        assert.equal(instance.exports.laser_fx_cross_style(0, 0, 2, 0, 1, 0, 0, 0, start), 4, 'cross precondition')
    }
    if (kind === 'geometry' && instance.exports.laser_fx_axis_sides) {
        assert.equal(instance.exports.laser_fx_axis_sides(2, 0, start), 4, 'axis precondition')
        assert.equal(instance.exports.laser_fx_sides(2, 0, 0, start), 4, 'sides precondition')
        words[1] = 3
        assert.equal(instance.exports.laser_fx_sides_contract(start, start+8), 4, 'four-word precondition')
    }
    console.log(kind, count, 'Wasm vectors passed')
}
