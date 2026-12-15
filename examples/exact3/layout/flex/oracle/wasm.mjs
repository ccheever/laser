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
    if (kind === 'item' && instance.exports.laser_fx_item_new) {
        const e = instance.exports
        const d = new Uint32Array(memory.buffer, start, 512)
        const result = start + 16
        const output = start + 8
        // Each bad call must be a precondition trap, even when that
        // operation would have touched only the start of a short buffer.
        for (const [name, size, width, prefix] of [
            ['item_new',131,55,[]], ['item_value',186,55,[16]],
            ['item_question',186,18,[19]], ['natural_step',122,70,[0]],
        ]) {
            for (const [n, k] of [[size-1,width],[size,width-1],[size,width]]) {
                d.fill(0)
                d.set([start+32,n,start+1024,k])
                const ok = n===size && k===width
                assert.equal(e['laser_fx_'+name](...prefix,start,output,result),ok ? 0 : 4,name+' length')
            }
        }
        d.fill(0)
        d.set([start+32,192,start+1024,18])
        assert.equal(e.laser_fx_item_question(24,start,output,result),0)
        assert.equal(d[4],0,"unknown question")
        for (const tag of [0,1,2,3]) {
            const valid = tag === 1 || tag === 2
            assert.equal(e.laser_fx_child_answer(tag,result),valid ? 0 : 4,'answer precondition')
            if (valid) assert.equal(d[4],tag)
        }
        for (const n of [105,106]) {
            d.set([start+32,n])
            assert.equal(e.laser_fx_fragment_matches(0,start,result),n===106 ? 0 : 4,'fragment length')
        }
    }
    console.log(kind, count, 'Wasm vectors passed')
}
