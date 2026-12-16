import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const h = Number(k.__heap_base.value)
k.memory.grow(2)
let checks=0, refusals=0, calls=0
function call(name,args,cap,withStatus=false,scalar=false) {
    let ram = Buffer.from(k.memory.buffer)
    let ptr=h+128, addr=h
    function slice(bytes, count) {
        const at=addr
        ram.writeUInt32LE(ptr,addr)
        ram.writeUInt32LE(count,addr+4)
        addr+=8
        ptr+=Math.ceil(bytes/4)*4
        return at
    }
    const a=args.map(x=>{
        if (typeof x==='number') return x
        const bytes=Buffer.from(x.buffer,x.byteOffset,x.byteLength)
        bytes.copy(ram,ptr)
        return slice(x.byteLength,x.length)
    })
    const start=ptr
    if (!scalar) a.push(slice(cap,name==='wall_time_reads'?cap/4:cap))
    const status=ptr
    if (withStatus) a.push(withStatus==='missing'?slice(0,0):slice(1,1))
    ram.fill(0xa5,start,ptr+1)
    const ret=h+80
    ram.writeBigInt64LE(0n,ret)
    assert.equal(k['laser_web_'+name](...a,ret),0,name)
    ram=Buffer.from(k.memory.buffer)
    const n=Number(ram.readBigInt64LE(ret))
    if (scalar) return n
    assert.equal(ram[ptr],0xa5)
    if (name==='wall_time_reads') return [n,0,Buffer.from(ram.subarray(start,start+cap))]
    assert.ok(n<=cap,name)
    if(n<0) refusals++
    if(n<0 && withStatus===true && ["turn_work_emit","clock_interval"].includes(name)) assert.equal(ram[status],0xa5)
    return [n,withStatus?ram[status]:0,Buffer.from(ram.subarray(start,start+Math.max(0,n)))]
}
for (const line of readFileSync('oracle/vectors.tsv','utf8').trimEnd().split('\n')) {
    const [entry,key,words,hex,code,answer='']=line.split('\t')
    if (process.argv[3] && !process.argv[3].split(',').includes(entry)) continue
    const t=Buffer.from(hex,'hex'), w=Uint32Array.from(words?words.split(',').map(Number):[])
    const v=Number(key), want=Buffer.from(answer,'hex')
    const simple={action:['clock_action',[w.slice(0,v),w.slice(v)]],enabled:['clock_enabled',[v]]}
    calls++
    if (simple[entry]) {
        assert.equal(call(...simple[entry],0,false,true),Number(want.toString()))
        continue
    }
    if(entry==='reads') {
        const fields=w.slice(v)
        const args=[w.slice(0,v),fields,t]
        const [n,_,ids]=call('wall_time_reads',args,fields.length/5*4)
        assert.ok(n>=0)
        const names=Array.from({length:n},(_,i)=>{
            const a=ids.readUInt32LE(i*4)*5
            return t.subarray(fields[a+3],fields[a+4]).toString()
        })
        assert.equal(names.join('\0'),want.toString())
        if(n) assert.equal(call('wall_time_reads',args,4*(n-1))[0],-1)
        continue
    }
    const table={
        clock:['clock_emit',[w,t],true],
        preflight:['clock_preflight',[t,...w],true],
        turn:['turn_work_emit',[v,t],true],
        interval:['clock_interval',[t],true],
        retire:['clock_retire',[v]],
        handoff:[v?'clock_handoff_wide':'clock_handoff',[w]],
        cold:['clock_cold_origin',[w.slice(0,v),w.slice(v)]],
        sample:['wall_time_sample',[v,w,t]],
        events:['wall_time_events',[v,w,t]],
        admit:['wall_time_admit',[w,t],true],
        row:v?['wall_time_emit_wide',[v,w,t],true]:['wall_time_emit',[w,t],true]
    }
    if(entry==='requirement') table[entry]=['clock_reason',[call('clock_requirement',[v,w],0,false,true)]]
    const [name,args,status]=table[entry]
    const [len,s,actual]=call(name,args,want.length,status)
    assert.equal(len,want.length,entry)
    assert.equal(s,Number(code))
    assert.deepEqual(actual,want,entry)
    if(want.length) assert.equal(call(name,args,want.length-1,status)[0],-1,entry)
    if(entry==='row' && v===0xffffffff && w[6]===7) {
        // usize::MAX - 6 fits exactly with all seven field positions.
        // One step further is an invalid descriptor on a 64-bit host.
        const offset=7+w[6]*2
        assert.equal(w[offset],0xfffffff9)
        const past=w.slice()
        past[offset]++
        assert.equal(call(name,[v,past,t],want.length+64,true)[0],-3)
    }
    checks++
}
assert.ok(calls)
if(process.argv[4]==='limits') assert.equal(call('timers_clock_limits',[],0,false,true),0,'clock failure paths')

// The Rust types rule out these calls. Verify negative lengths and preserve
// caller canaries on either side of the published payload.
const words=(...values)=>Uint32Array.from(values)
const empty=Buffer.alloc(0), invalid=Buffer.from([0xff])
let misuse=0
for(const [name,args] of Object.entries({turn_work_emit:[0,empty],clock_interval:[empty],clock_preflight:[empty,0,0,0],clock_emit:[new Uint32Array(7),empty],wall_time_admit:[words(0,6,0,0,0,0,0),empty],wall_time_emit:[words(0,6,0,0,0,0,0),empty]})){
    if(k["laser_web_"+name]) {assert.equal(call(name,args,200,"missing")[0],-1,name); misuse++}
}
function reject(name,args,n=-3,withStatus=true) {
    if(!k['laser_web_'+name]) return
    assert.equal(call(name,args,80,withStatus)[0],n,name)
    misuse++
}
for(const key of [3,4,255,256,0xffffffff]) reject('turn_work_emit',[key,empty])
for(const key of [0,1,2]) reject('turn_work_emit',[key,invalid],-2)
reject('clock_interval',[invalid],-2)
reject('clock_handoff_wide',[words(1)],-3,false)
if(k.laser_web_clock_handoff_wide) {
    const [n,,emptyList]=call('clock_handoff_wide',[words()],256)
    assert.ok(n>0)
    assert.deepEqual(emptyList,call('clock_handoff',[words()],256)[2])
    misuse++
}
reject('clock_reason',[5],-3,false)
reject('clock_retire',[2],-3,false)
reject('clock_cold_origin',[words(2),words()],-3,false)
reject('clock_cold_origin',[words(0),words(1)],-3,false)
reject('clock_preflight',[invalid,0,0,0],-2)
reject('clock_preflight',[empty,2,0,0])
reject('clock_preflight',[empty,0,2,0])
if(k.laser_web_clock_emit){
    const entry=Buffer.from("/*clock.entry*/")
    assert.equal(call("clock_emit",[words(0,0,0,0,0,0,entry.length),entry],40,true)[0],0)
    misuse++
}
reject('clock_emit',[words(),invalid],-2)
for (const n of [0,1,6,8,14,16]) reject('clock_emit',[new Uint32Array(n),empty])
for(const i of [0,1,2,3,4,5,6,8,9,10,11,12,13,14]) {
    const w=new Uint32Array(15)
    w[i]=2
    reject('clock_emit',[w,empty])
}
reject('clock_emit',[new Uint32Array(7),Buffer.from('x')])
for(const [a,b] of [[1,2],[2,1],[0,1],[3,2]]) {
    reject('clock_emit',[words(0,0,0,0,0,0,a,10,1,0,0,0,b,2,2),Buffer.from('é')])
}
if(k.laser_web_clock_requirement){
    for(const [flag,w] of [[2,words()],[0,words(0)],[0,words(0,0)]]) {
        assert.equal(call('clock_requirement',[flag,w],0,false,true),5)
        misuse++
    }
}
if(k.laser_web_wall_time_emit) {
    // A baked-value span can be empty at the end of the final field.
    // Its end cannot move back into the last name.
    const row=end=>words(0,6,0,0,0,0,1,0,4,0,0,0,end,0,8)
    const names=Buffer.from('seedseed')
    assert.ok(call('wall_time_emit',[row(4),names],1024,true)[0]>0)
    misuse++
    reject('wall_time_emit',[row(3),names])
}
for(const key of ['admit','emit']) {
    const name='wall_time_'+key
    reject(name,[words(),invalid],-2)
    reject(name,[words(),empty])
    for(const i of [3,4,6]) {
        const w=words(0,6,0,0,0,0,0)
        w[i]=2
        reject(name,[w,empty])
    }
    reject(name,[words(0,6,0,0,0,0,1,2,1),empty])
}
for(const w of [[],[0,0,0,0],[0,2,0,0,0],[0,0,2,0,0],[0,0,0,1,0],[0,0,0,0,1],[0,0,0,0,0,1]]) {
    reject('wall_time_emit',[words(0,6,0,0,0,0,0,...w),empty])
}
for (const a of [[0,0,1,2,2],[0,0,0,0,1]]) reject('wall_time_reads',[words(),words(...a),Buffer.from('é')],-3,false)
reject('wall_time_reads',[words(0),words(),empty],-3,false)
reject('wall_time_reads',[words(),words(0),empty],-3,false)
reject('wall_time_reads',[words(),words(),invalid],-2,false)
for(const a of [[0,0,1,1,1],[0,0,0,1,0],[0,0,0,0,1]]) reject('wall_time_reads',[words(),words(...a),empty],-3,false)
reject('wall_time_sample',[0,words(),invalid],-2,false)
reject("wall_time_sample",[0,words(1,1,14,15),Buffer.from("resolvedLocale")],-3,false)
reject('wall_time_sample',[2,words(0,0),empty],-3,false)
for(const w of [[],[0],[1,0],[0,1],[0,0,0],[1,0,1]])reject('wall_time_sample',[0,words(...w),empty],-3,false)
reject('wall_time_sample',[1,words(1,0,4),Buffer.from("seed")],-3,false)
reject('wall_time_events',[0,words(),invalid],-2,false)
reject('wall_time_events',[0,words(1),empty],-3,false)
reject('wall_time_events',[2,words(),empty],-3,false)
console.log(JSON.stringify({calls,checks,refusals,misuse}))
