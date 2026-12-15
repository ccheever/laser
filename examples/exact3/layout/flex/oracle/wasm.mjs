import {runInNewContext} from 'node:vm'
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
    if (kind === 'frame' && instance.exports.laser_fx_f_run) {
        const e = instance.exports
        const d = new Uint32Array(memory.buffer,start,1024)
        function call(op,row,want) {
            d.fill(0)
            d.set([start+32,Math.max(12,row.length),start+2048,6])
            d.set(row,8)
            d.fill(0xfeedbeef,512,519)
            assert.equal(e.laser_fx_f_run(op,start,start+8),0)
            assert.deepEqual([...d.slice(512,519)],Array.from({length:6},(_,i)=>want[i]??0).concat(0xfeedbeef))
        }
        for (const [n,k] of [[11,6],[12,5]]) {
            d.set([start+32,n,start+2048,k])
            assert.equal(e.laser_fx_f_run(1,start,start+8),4)
        }
        assert.equal(e.laser_fx_f_open(5,0,start+32),4)
        assert.equal(e.laser_fx_f_open(0,3,start+32),4)
        assert.equal(e.laser_fx_f_open(4,2,start+32),0)
        d.set([start+128,5])
        assert.equal(e.laser_fx_f_commit(start+32,1,0,start),4)
        d[1]=6
        assert.equal(e.laser_fx_f_commit(start+32,1,3,start),4)
        call(0,[6],[])
        call(1,[3],[1,0,1])
        call(2,[2],[1,1,1])
        for (let tag=0;tag<4;tag++) {
            call(3,[tag,1],[+(tag===2)])
            for(let q=0;q<3;q++) call(4,[tag,q,1],tag===1 && q===0?[1,1]:[])
        }
        call(7,[0],[4])
        call(7,[2,0,1],[2,63])
        call(7,[3,0,0],[3,64])
        call(8,[64,64,10],[])
        call(8,[65,64,10],[])
        call(8,[63,64,0],[0,1])
        call(8,[63,64,1],[1,1])
        call(9,[5,1,7,1,0],[])
        call(9,[5,1,7,0,1],[])
        call(9,[5,1,7,1,1,...Array(7).fill(0),5,1,1],[1])
        call(6,[1,2,5,1,7,2],[4])
        call(6,[1,2,5,1,7,1],[1])
        call(6,[1,2,5,1,7,0],[3])
        call(6,[1,1,5,1,7,0],[2,1,1])
        call(6,[1,2,5,0,7,2],[3])
        call(6,[1,2,5,1,0,2],[3])
        call(6,[1,2,0,1,7,2],[3])
        call(10,[5,1,7,1,1,...Array(7).fill(0),5,1,1],[])
        const expected = {12:[],13:[]}
        for (let offset=0;offset<data.length;) {
            const tag=data.readUInt32LE(offset),n=data.readUInt32LE(offset+4),k=data.readUInt32LE(offset+8)
            offset+=12
            if (tag===12 || tag===13) {
                const base=tag===12 ? data.readUInt32LE(offset) : 0
                for (let i=0;i<k;i++) expected[tag][base+i]=data.readUInt32LE(offset+(n+i)*4)
            }
            offset+=4*(n+k)
        }
        for (const [id,fn] of [[12,e.laser_fx_edges_table],[13,e.laser_fx_edges_moved]]) {
            const bytes=expected[id]
            const buf=new Uint8Array(memory.buffer,start+32,bytes.length+1)
            assert.ok(bytes.length)
            for (const size of [0,bytes.length-1,bytes.length,bytes.length+1]) {
                buf.fill(201)
                d.set([start+32,size])
                assert.equal(fn(start,start+8),0)
                assert.equal(d[2],bytes.length)
                for(let i=0;i<buf.length;i++){
                    const value=size>=bytes.length && i<bytes.length?bytes[i]:201
                    assert.equal(buf[i],value,'edge output byte '+i)
                }
            }
        }
        for(const n of [16,17]) {
            d.set([start+32,0,start+2048,n])
            assert.equal(e.laser_fx_edges_read(start,0,0,start+8),n===16?4:0)
        }
        d.set([start+32,0,start+48,0,start+2048,1])
        assert.equal(e.laser_fx_edges_differing(start,start+8,1,0,start+16),4)
    }
    if (kind === 'simple' && instance.exports.laser_fx_i_gate) {
        const e = instance.exports
        const d = new Uint32Array(memory.buffer,start,1024)
        for (const [fn,n,k] of [['i_gate',8,4],['i_metrics',106,28],['i_child',144,64],['i_natural',119,61],['i_line',117,20],['i_accumulate',73,8],['i_cross',173,61],['i_place',137,16],['i_reuse',4,3],['i_include',68,16],['i_publish',69,24]]) {
            for (const [a,b] of [[n-1,k],[n,k-1],[n,k]]) {
                d.fill(0)
                d.set([start+32,a,start+2048,b])
                d[512+k] = 0xfeedbeef
                const args = fn==='i_gate' ? [255,start] : [start]
                assert.equal(e['laser_fx_'+fn](...args,start+8),a===n && b===k ? 0 : 4,fn+' capacity')
                assert.equal(d[512+k],0xfeedbeef,fn+' output boundary')
            }
        }
        d.fill(0)
        d.set([start+32,8,start+2048,4])
        d.set([0,1,1,0,1],8)
        assert.equal(e.laser_fx_i_gate(0,start,start+8),0)
        assert.equal(d[512],0,'provisional answer')
        d.set([1,8,0,1,1,1,1],8)
        assert.equal(e.laser_fx_i_gate(4,start,start+8),0)
        assert.equal(d[514],0,'already validated')
        d.fill(0)
        d.set([start+32,106,start+2048,28])
        d[8+98]=1
        d[8+105]=1
        d[512]=123
        assert.equal(e.laser_fx_i_metrics(start,start+8),0)
        assert.equal(d[512],0,'missing child style')
        d[1]=144
        d[3]=64
        d[8+101]=2
        d[512]=123
        assert.equal(e.laser_fx_i_child(start,start+8),0)
        assert.equal(d[512],0,'invalid main axis')
        for (const [fn,n,k,fields] of [
            ['i_cross',173,61,[[61,2],[40,99]]],
            ['i_accumulate',73,8,[[60,2],[39,100],[41,10]]],
            ['i_line',117,20,[[19,11],[108,2]]],
            ['i_line',117,20,[[19,14],[11,20],[114,1],[115,1]]],
        ]) {
            d.fill(0)
            d.set([start+32,n,start+2048,k])
            for (const [i,v] of fields) d[8+i]=v
            assert.equal(e['laser_fx_'+fn](start,start+8),0)
            assert.ok(d.subarray(512,512+k).every(x=>x===0),fn+' rejects invalid index')
        }
        // The ABI accepts signed raw borders. An explicit zero Px
        // minimum skips resolution even if the original edge is negative.
        for (const [fn,n,k,slot] of [['i_metrics',106,28,8],['i_child',144,64,17]]) {
            d.fill(0)
            d.set([start+32,n,start+2048,k])
            d[8+2]=1
            d[8+3]=2
            d[8+19]=0xffffffff
            d[8+56]=1
            d[8+98]=1
            assert.equal(e['laser_fx_'+fn](start,start+8),0)
            assert.equal(d[512],1)
            assert.equal(d[512+slot],0xffffffff,'signed border with zero minimum')
        }
        // These private snapshots bypass caller filtering. A static
        // item can carry an authored inset. A natural baseline may
        // overflow the new height when the line stretches a leaf.
        for (const [flags,baseline] of [[5,17],[4,31],[1,31]]) {
            d.fill(0)
            d.set([start+32,137,start+2048,16])
            const row=d.subarray(8)
            row[18]=row[19]=row[20]=row[21]=row[40]=0x80000000
            row[25]=flags
            row[41]=21
            row[58]=1
            row[59]=31
            row[89]=1
            row[99]=17
            row[132]=1
            row[133]=0x3f800000
            assert.equal(e.laser_fx_i_place(start,start+8),0)
            assert.equal(d[512],1)
            assert.equal(d[517],0,'inset on a static child')
            assert.equal(d[525],baseline,'stretched leaf baseline')
        }
        d.fill(0)
        d.set([start+32,68,start+2048,16])
        d[8+66]=1
        d[8+67]=2
        assert.equal(e.laser_fx_i_include(start,start+8),0)
        assert.equal(d[526],0,'unproved child invalidates the accumulated proof')
        d.fill(0)
        d.set([start+32,69,start+2048,24])
        d[8+54]=1431655765
        assert.equal(e.laser_fx_i_publish(start,start+8),0)
        assert.equal(d[518],0xffffffff,'saturating work charge')
        assert.equal(d[519],2,'unproved parent')
    }
    if (kind === 'patch' && instance.exports.laser_fx_p_rule) {
        const e = instance.exports
        const d = new Uint32Array(memory.buffer,start,512)
        for (const [fn,n,k] of [['p_rule',36,8],['p_min',14,5],['p_head',138,21]]) {
            for (const [a,b] of [[n-1,k],[n,k-1],[n,k]]) {
                d.fill(0)
                d.set([start+32,a,start+1024,b])
                const args = fn==='p_rule' ? [255,start] : fn==='p_head' ? [start,0] : [start]
                assert.equal(e['laser_fx_'+fn](...args,start+8),a===n && b===k ? 0 : 4,fn+' capacity')
                if (fn==='p_rule' && a===n && b===k) assert.ok(d.subarray(256,264).every(x=>x===0))
            }
        }
        const line = new Uint32Array(memory.buffer,start,900)
        for (const [a,b,c] of [[31,16,576],[172,15,576],[172,16,575],[172,16,576],[32,16,576]]) {
            line.fill(0)
            line.set([start+32,a,start+768,b,start+1024,c])
            line[8]=1
            line[38]=1
            if (a===32) {
                // An invalid gap must decline before reading any child.
                line[8]=0
                line[9]=1
                line[30]=1
                line[31]=0x7fc00000
            }
            line[832]=0xabcdef01
            assert.equal(e.laser_fx_p_step(start,start+8,start+16),a>=32 && b===16 && c===576 ? 0 : 4,'patch capacity')
            assert.equal(line[256],0,'decline invalid child or gap')
            assert.equal(line[832],0xabcdef01,'patch storage boundary')
        }
        for (const [a,b,c] of [[102,21,6],[103,20,6],[103,21,5],[103,21,6]]) {
            d.fill(0)
            d.set([start+32,a,start+768,b,start+1024,c])
            assert.equal(e.laser_fx_p_width(start,start+8,start+16),a===103 && b===21 && c===6 ? 0 : 4,'min width capacity')
        }
        for (const n of [8,9]) {
            d.fill(0)
            d.set([start+32,n])
            assert.equal(e.laser_fx_p_clean(start,start+1024),n===9 ? 0 : 4,'dirty row')
        }
    }
    if (kind === 'support' && instance.exports.laser_fx_compact) {
        const e = instance.exports
        const d = new Uint32Array(memory.buffer,start,512)
        const result = start+1800
        for (const [n,k,expected] of [[2,0,4],[3,0,0],[4,5,4],[10,5,4],[11,4,4],[11,5,0],[19,9,4],[19,10,0]]) {
            d.fill(0)
            d.set([start+32,n,start+1024,k])
            assert.equal(e.laser_fx_s_distribute(start,start+8,result),expected,'simple line capacity')
        }
        // The final share rounds to i64 MAX. Adding the positive base
        // would overflow. A rejected credit leaves the cursor unchanged,
        // so ignoring that rejection must also fail this progress check.
        d.fill(0)
        d.set([start+32,11,start+1024,5])
        d.set([0xffffffff,0x7fffffff,1,1,1,0,0x80000000,0,0x3f800000,0,0],8)
        d[450]=1
        const overflow = () => e.laser_fx_s_distribute(start,start+8,result)
        assert.equal(runInNewContext('overflow()', {overflow}, {timeout:3000}),0)
        assert.equal(d[450],0,'simple line checked addition')
        for (const [fn,n,k] of [['s_scan',14,9],['s_leaf',27,13],['s_loan',18,18]]) {
            for (const [a,b] of [[n-1,k],[n,k-1],[n,k]]) {
                d.fill(0)
                d.set([start+32,a,start+1024,b])
                const args = fn==='s_leaf' ? [] : [0]
                assert.equal(e['laser_fx_'+fn](...args,start,start+8),a===n && b===k ? 0 : 4,fn+' loan')
            }
        }
        d.fill(0)
        d.set([start+32,18,start+1024,18])
        d.set([0,1],8)
        d.fill(0xffffffff,256,274)
        assert.equal(e.laser_fx_s_loan(255,start,start+8),0)
        assert.ok(d.subarray(256,274).every(v=>v===0),'unknown support loan')
        for (const [fn,n,args] of [['s_empty_item',60,[]],['s_empty_line',19,[42]]]) {
            for (const a of [n-1,n]) {
                d.fill(0xffffffff)
                d.set([start+32,a])
                assert.equal(e['laser_fx_'+fn](...args,start),a===n ? 0 : 4,fn+' capacity')
                assert.equal(d[8+n],0xffffffff,'end of storage')
            }
        }
        // Grid lanes still select Grid at the final inline tag. The
        // next three tags select Block for this restricted solver.
        for (const [tag,solver] of [[4,0],[5,1],[6,1],[7,2],[10,2],[11,0],[12,0],[13,0],[14,0]]) {
            assert.equal(e.laser_fx_s_display(tag,result),0)
            assert.equal(d[450],solver,'inline solver tag')
        }
        assert.equal(e.laser_fx_s_last(0,result),4)
        for (const [found,old,now,descend] of [[0,0n,0n,1],[1,0n,0n,0],[1,2n,2n+(1n<<32n),1]]) {
            d[450]=0
            assert.equal(e.laser_fx_s_recurse(found,old,now,result),0)
            assert.equal(d[450],descend,'previous child epoch')
        }
        for (const [fn,n,k,m] of [['s_abs',161,29,48],['s_width',103,21,12]]) {
            for (const [a,b,c] of [[n-1,k,m],[n,k-1,m],[n,k,m-1],[n,k,m]]) {
                d.fill(0)
                d.set([start+32,a,start+900,b,start+1100,c])
                const valid = a===n && b===k && c===m
                assert.equal(e['laser_fx_'+fn](start,start+8,start+16),valid ? 0 : 4,fn+' capacity')
            }
        }
        for (const [a,b] of [[111,33],[112,32],[112,33]]) {
            d.fill(0)
            d.set([start+32,a,start+1024,b])
            assert.equal(e.laser_fx_s_abs_root(start,start+8),a===112 && b===33 ? 0 : 4,'absolute root capacity')
        }
        for (const [bits,answer] of [[0x80000000,0],[0x7f7fffff,0],[0x7f800000,1],[0x7fc00000,1]]) {
            d.fill(0)
            d.set([start+32,10])
            d.set([1,2,0,0,0,1,bits,0,0,0,0],8)
            assert.equal(e.laser_fx_s_percent(start,result),4,'percent capacity')
            d[1]=11
            assert.equal(e.laser_fx_s_percent(start,result),0)
            assert.equal(d[450],answer,'finite nonnegative pixel shield')
        }
        for (const [fn,n,tag] of [['compact',2,0],['s_admit',128,256]]) {
            for (const a of [n-1,n]) {
                d.fill(0)
                d.set([start+32,a])
                assert.equal(e['laser_fx_'+fn](255,start,result),a===n ? 0 : 4,fn+' loan')
                if (a===n) assert.equal(d[450],tag,fn+' unknown tag')
            }
        }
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
