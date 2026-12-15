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
    if (kind === 'layout' && instance.exports.laser_fx_resume_step) {
        const e = instance.exports
        const w = new Uint32Array(memory.buffer,start,384)
        for (const [n,k] of [[63,16],[64,15],[64,16]]) {
            w.fill(0)
            w.set([start+32,n,start+320,k])
            assert.equal(e.laser_fx_resume_step(255,start,start+8),n===64 && k===16 ? 0 : 4,'resume capacity')
        }
        for (const [n,k] of [[47,16],[48,15],[48,16],[144,16],[145,16]]) {
            w.fill(0)
            w.set([start+32,n,start+640,k])
            w[8+141]=1
            assert.equal(e.laser_fx_layout_start(7,start,start+8),n>=48 && k===16 ? 0 : 4,'start capacity')
            assert.equal(w[168],0,'missing header or calc term')
        }
        for (const [n,k] of [[155,33],[156,32],[156,33]]) {
            w.fill(0)
            w.set([start+32,n,start+672,k])
            assert.equal(e.laser_fx_layout_line(255,start,start+8),n===156 && k===33 ? 0 : 4,'line capacity')
            if (n===156 && k===33) assert.equal(w[168+31],0,'unknown line operation must not enter Place')
        }
        for (const [n,k] of [[305,27],[306,26]]) {
            w.fill(0)
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_place(start,start+8),4,'place capacity')
        }
        for (const [n,k] of [[271,29],[272,28]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_finish(start,start+8),4,'finish capacity')
        }
        for (const [n,k] of [[173,7],[174,6]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_choice(255,start,start+8),4,'choice capacity')
        }
        w.fill(0)
        w.set([start+32,174,start+1280,7])
        assert.equal(e.laser_fx_layout_choice(255,start,start+8),0)
        assert.equal(w[320],0,'unknown operation must not ask for placement')
        for (const [n,k] of [[167,10],[168,9]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_advance(255,start,start+8),4,'advance capacity')
        }
        for (const [n,k] of [[47,10],[48,9]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_dispatch(255,start,start+8),4,'dispatch capacity')
        }
        for (const [n,k] of [[136,6],[137,5]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_inline(255,start,start+8),4,'inline capacity')
        }
        for (const [n,k] of [[63,8],[64,7]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_cold(255,start,start+8),4,'cold capacity')
        }
        for (const [n,k] of [[97,11],[98,10]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_position(255,start,start+8),4,'position capacity')
        }
        for (const [n,k,r] of [[174,24,192],[175,23,192],[175,24,191],[175,24,192]]) {
            w.fill(0)
            w.set([start+32,n,start+800,r,start+1280,k])
            w.fill(0xffffffff,320,344)
            const ok = n===175 && k===24 && r===192
            assert.equal(e.laser_fx_layout_positioned(255,start,start+8,start+16),ok ? 0 : 4,'positioned capacity')
            if (ok) assert.ok(w.subarray(320,344).every(v=>v===0),'positioned unknown tag')
        }
        for (const [n,r,expected] of [[175,711,4],[175,712,0],[182,743,4],[182,744,0]]) {
            w.fill(0)
            w.set([start+32,n,start+800,r,start+1600,24])
            assert.equal(e.laser_fx_layout_positioned(60,start,start+8,start+16),expected,'positioned calc loan')
        }
        for (const [n,k] of [[3,1],[4,0]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_order(255,start,start+8,start+24),4,'order capacity')
        }
        for (const [fn,n,k] of [
            ['advance',168,10], ['dispatch',48,10], ['inline',137,6],
            ['cold',64,8], ['position',98,11], ['route',4,6]
        ]) {
            w.fill(0)
            w.set([start+32,n,start+1280,k])
            w.set([1,3,1,1],8)
            w.fill(0xffffffff,320,320+k)
            assert.equal(e['laser_fx_layout_'+fn](255,start,start+8),0)
            assert.ok(w.subarray(320,320+k).every(v=>v===0),fn+' unknown tag')
        }
        for (const [op,length,live,expected] of [
            [255,5,1,0xffffffff],[62,1,1,0xffffffff],[63,5,2,0xffffffff],
            [63,5,0,0xffffffff],[62,1,0,17],[62,5,1,9],[62,9,2,17]
        ]) {
            w.fill(0)
            w.set([start+32,4,start+1280,length])
            w[320]=live
            assert.equal(e.laser_fx_layout_order(op,start,start+8,start+24),0)
            assert.equal(w[6],expected,'heap growth and rejection')
            assert.equal(w[320],live,'heap published incomplete insertion')
        }
        for (const [n,k] of [[3,6],[4,5]]) {
            w.set([start+32,n,start+1280,k])
            assert.equal(e.laser_fx_layout_route(255,start,start+8),4,'route capacity')
        }
        for (const n of [6,7]) {
            w.set([start+32,n])
            assert.equal(e.laser_fx_resume_index(start,start+8),n===7 ? 0 : 4,'index capacity')
        }
    }
    if (kind === 'measure' && instance.exports.laser_fx_intrinsic_new) {
        const e = instance.exports
        const w = new Uint32Array(memory.buffer,start,512)
        const frame = start+8, out = start+16, result = start+24
        const init = (length,slots,room) => {
            w.fill(0)
            w.set([start+32,length,start+640,slots,start+1152,room])
        }
        for (const [n,s] of [[117,117],[118,116],[118,117]]) {
            init(n,s,0)
            assert.equal(e.laser_fx_intrinsic_new(start,frame,result),n===118 && s===117 ? 0 : 4,'new capacity')
        }
        for (const [n,s,k] of [[142,117,21],[143,116,21],[143,117,20]]) {
            init(n,s,k)
            assert.equal(e.laser_fx_intrinsic_step(start,frame,out,result),4,'step capacity')
        }
        // A stale or unexpected answer must leave pending state intact.
        for (const [tag,columns,pending,index,gen,status] of [
            [1,0,0,0,0,0], [3,0,0,0,0,13], [4,0,0,0,0,13],
            [3,1,0,0,0,13], [0,0,1,0,0,13], [3,0,1,1,0,13], [4,0,1,0,1,13]
        ]) {
            init(143,117,21)
            w.set([tag,index,gen],8)
            w[165]=columns
            w[168]=pending
            const prior=w.slice(160,277)
            assert.equal(e.laser_fx_intrinsic_step(start,frame,out,result),0)
            assert.equal(w[6],status,'intrinsic protocol')
            assert.deepEqual(w.slice(160,277),prior)
        }
    }
    if (kind === 'fast' && instance.exports.laser_fx_admit_parent) {
        const e = instance.exports
        const d = new Uint32Array(memory.buffer,start,512)
        const result = start + 1408
        const state = start + 8
        for (const [name,size,width] of [
            ['admit_parent',131,6], ['admit_item',131,6], ['diagnose_start',131,13],
            ['diagnose_child',131,13], ['diagnose_fast_path_exit',33,13],
        ]) {
            for (const [n,k] of [[size-1,width],[size,width-1],[size,width]]) {
                d.fill(0)
                d.set([start+32,n,start+1024,k])
                const status=name==='diagnose_fast_path_exit' ?
                    e.laser_fx_diagnose_fast_path_exit(start,0,0,state,result) :
                    e['laser_fx_'+name](start,state,result)
                assert.equal(status,n===size && k===width ? 0 : 4,name+' capacity')
            }
        }
        for (const n of [3,4,5,6]) {
            d.fill(0)
            d.set([start+32,n])
            assert.equal(e.laser_fx_admit_finish(0n,start),n>=6 ? 0 : 4,'finish capacity')
            assert.equal(e.laser_fx_bases_add(start,0n,0,0,0),n>=4 ? 0 : 4,'add capacity')
            assert.equal(e.laser_fx_bases_add(start,0n,-1,0,0),4,'negative base')
            assert.equal(e.laser_fx_bases_exit(start,0n,0n,result),n>=4 ? 0 : 4,'exit capacity')
        }
        d.fill(0)
        assert.equal(e.laser_fx_stack_index(start,result),4,'empty stack')
        assert.equal(e.laser_fx_stack_step(start,0,0,0n,result),4,'empty step')
        d[0]=1
        assert.equal(e.laser_fx_stack_index(start,result),0,'one element')
        assert.equal(e.laser_fx_stack_step(start,0,0,0n,result),0,'last step')
        assert.equal(d[0],0)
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
