import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const binary = new WebAssembly.Module(readFileSync(process.argv[2]))
const rows = name => readFileSync('oracle/'+name+'.tsv','utf8').trimEnd().split('\n').map(r=>r.split('\t'))
let calls=0
function invoke(name,args,want) {
    const k = new WebAssembly.Instance(binary).exports
    const base = k.memory.grow(1)*65536
    const buf = Buffer.from(k.memory.buffer)
    let data = base+128
    let field = base
    function slice(bytes) {
        buf.writeUInt32LE(data,field)
        buf.writeUInt32LE(bytes.length,field+4)
        bytes.copy(buf,data)
        data+=bytes.length
        field+=8
        return field-8
    }
    const argv = args.map(a=>typeof a==='number'?a:slice(a))
    const ptr = data
    if (typeof want!=='boolean') argv.push(slice(Buffer.alloc(want.length)))
    const ret = base+112
    assert.equal(k['laser_web_'+name](...argv,ret),0,name)
    const mem = Buffer.from(k.memory.buffer)
    if (typeof want==='boolean') assert.equal(mem[ret],+want)
    else {
        assert.equal(Number(mem.readBigInt64LE(ret)),want.length,name)
        assert.deepEqual(mem.subarray(ptr,data),want,name)
    }
    calls++
}
for (const [s,ok] of rows('tags')) invoke('valid_custom_element_tag',[Buffer.from(s)],ok==='true')
for (const [kind,...fields] of rows('bodies')) {
    const a=fields.map(x=>Buffer.from(x,'hex'))
    const want=a.pop()
    if(kind[0]==='s') invoke('publication_script',[...a,+kind[1]],want)
    else {
        a.splice(2,0,+kind[1])
        invoke('fragment_document',a,want)
    }
}
for (const [mode,...fields] of rows('modules')) {
    const a=fields.map(x=>Buffer.from(x,'hex'))
    const want=a.pop()
    invoke('bundle_module',[...a,+mode,+(mode!=='0'),+(mode==='2')],want)
}
console.log(calls)
