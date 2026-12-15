// Run real sibling exports in the same source join and pass their bytes into K.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const p=k.memory.grow(2)*65536
const ram=Buffer.from(k.memory.buffer)
function lend(d,offset,bytes,stride=1){
    const b=Buffer.isBuffer(bytes)?bytes:Buffer.from(bytes.buffer)
    b.copy(ram,p+offset)
    ram.writeUInt32LE(p+offset,p+d)
    ram.writeUInt32LE(b.length/stride,p+d+4)
    return p+d
}
const result=p+80
const dst=lend(40,4096,Buffer.alloc(8192))
const read=()=>ram.subarray(p+4096,p+4096+Number(ram.readBigInt64LE(result)))
const stats={derives:0,calls:0,cold:0,keys:0}
for(const line of readFileSync('../derives/oracle/vectors.tsv','utf8').trim().split('\n')){
    const [kind,scope,journal,hex]=line.split('\t')
    if(kind==='call'){
        const values=lend(0,144,Buffer.from('v,i'))
        assert.equal(k.laser_web_derives_call(+scope,+journal,2,3,values,dst,result),0)
        const call=Buffer.from(read())
        assert.deepEqual(call,Buffer.from(hex,'hex'))
        // Two paths to the same invocation must leave a single version input.
        const text=lend(8,512,Buffer.concat([call,call]))
        const ends=lend(16,192,new Uint32Array([call.length,call.length*2]),4)
        const ids=lend(24,256,new Uint32Array(3),4)
        assert.equal(k.laser_web_bindings_versions(text,ends,1,ids,result),0)
        assert.equal(ram.readBigInt64LE(result),2n)
        const expected=Buffer.compare(call,Buffer.from('nav'))<0?[1,0]:[0,1]
        assert.deepEqual(Array.from(new Uint32Array(k.memory.buffer,p+256,2)),expected)
        stats.calls++
        continue
    }
    if(kind!=='runtime')continue
    assert.equal(k.laser_web_derive_emit(+scope,+journal,dst,result),0)
    assert.deepEqual(read(),Buffer.from(hex,'hex'))
    stats.derives++
}
function float(word){
    ram.writeBigUInt64LE(BigInt(word),p+112)
    return ram.readDoubleLE(p+112)
}
const scoped=process.argv[3]==="scope"
if(!scoped)for(const line of readFileSync('../windows/oracle/cold.tsv','utf8').trim().split('\n')){
    const [pitch,height,count,expected]=line.split(' ')
    assert.equal(k.laser_web_window_cold_count(float(pitch),float(height),+count,result),0)
    assert.equal(ram.readUInt32LE(result),+expected)
    stats.cold++
}
for(const [op,flags,outer,key,request,dominated] of JSON.parse(readFileSync('oracle/queries.json'))){
    if(op!==14||!request)continue
    const a=lend(0,144,new Uint32Array([0,2]),4)
    let names=Buffer.from('ab')
    if(scoped){
        const frames=lend(24,512,Buffer.from([1,0,0,0,97,1,0,0,0,98,1,0,0,0,99,0,0,0,0]))
        assert.equal(k.laser_web_expr_scope(2,0,1,0,frames,dst,result),0)
        assert.deepEqual(read(),Buffer.from('a,b'))
        names=Buffer.concat([read().subarray(0,1),read().subarray(2)])
        stats.scopes=(stats.scopes??0)+1
    }
    const ends=lend(8,192,new Uint32Array([0,1,2]),4)
    const text=lend(16,256,names)
    assert.equal(k.laser_web_shapes_emit(54,a,ends,text,dst,result),0)
    assert.deepEqual(read(),Buffer.from(key))
    const enclosing=lend(24,384,Buffer.from(outer))
    ram.writeUInt32LE(read().length,dst+4)
    assert.equal(k.laser_web_bindings_row_action(1,flags,enclosing,dst,result),0)
    assert.equal(ram.readUInt32LE(result),dominated)
    ram.writeUInt32LE(8192,dst+4)
    stats.keys++
}
assert.ok((scoped?stats.scopes:stats.cold)&&stats.keys&&stats.derives&&stats.calls)
console.log(JSON.stringify(stats))
