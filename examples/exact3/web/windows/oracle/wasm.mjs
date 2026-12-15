import {brotliCompressSync} from 'node:zlib'
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const heap=Number(k.__heap_base.value)
k.memory.grow(3)
const ram=Buffer.from(k.memory.buffer)
const data=heap+128, result=heap+64
function bytes(name,args,expected) {
    ram.writeUInt32LE(data,heap)
    ram.writeUInt32LE(65536,heap+4)
    ram.fill(0xaa,data,data+65537)
    assert.equal(k['laser_web_'+name](...args,heap,result),0)
    assert.equal(ram.readBigInt64LE(result),BigInt(expected.length))
    assert.ok(ram.subarray(data,data+expected.length).equals(expected),name)
    assert.equal(ram[data+65536],0xaa)
}
const fixture=name=>readFileSync(new URL(name,import.meta.url),'utf8').trimEnd()
const stats={cold:0,reach:0,window:0,sample:0}
function float(bits) {
    ram.writeBigUInt64LE(BigInt(bits),heap)
    return ram.readDoubleLE(heap)
}
for (const row of fixture('cold.tsv').split('\n')) {
    const [pitch,height,n,expected]=row.split(/\s+/)
    assert.equal(k.laser_web_window_cold_count(float(pitch),float(height),+n,result),0)
    assert.equal(ram.readUInt32LE(result),+expected)
    stats.cold++
}
for (const row of fixture('runtime.tsv').split('\n')) {
    const [kind,...args]=row.split(' ')
    if (!['w','r'].includes(kind)) continue
    const expected=Buffer.from(args.pop(),'hex')
    const bits=args.splice(-2).map(BigInt)
    const api=kind==='w'?'window':'reach'
    bytes(api+'_runtime',[...args.map(Number),...bits],expected)
    if (kind==='r' && args.join(' ')==='2 0') {
        const limits=JSON.parse(fixture('ratchets.json')).reach_helper
        const emitted=ram.subarray(data,data+expected.length)
        stats.helper={raw:emitted.length,brotli:brotliCompressSync(emitted).length}
        assert.ok(stats.helper.raw<=limits.raw && stats.helper.brotli<=limits.brotli)
    }
    stats[api]++
}
const {config,displacement,velocities,rows}=JSON.parse(fixture('height.json'))
for (const [t,values] of rows) for (const [i,v] of velocities.entries()) {
    assert.equal(k.laser_web_height_sample(...config,displacement,v,t,result),0)
    assert.ok(Math.abs(ram.readDoubleLE(result)-values[i])<1e-9)
    stats.sample++
}
assert.ok(stats.helper)
console.log(JSON.stringify(stats))
