import {readFileSync,writeFileSync} from 'node:fs'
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
        const words=bytes instanceof Uint32Array
        if (words) data=(data+3)&~3
        buf.writeUInt32LE(data,field)
        buf.writeUInt32LE(bytes.length,field+4)
        if (words) bytes.forEach((v,i)=>buf.writeUInt32LE(v,data+4*i))
        else bytes.copy(buf,data)
        data+=bytes.byteLength
        field+=8
        return field-8
    }
    const argv = args.map(a=>typeof a==='number'?a:slice(a))
    const ptr = data
    if (Buffer.isBuffer(want)) argv.push(slice(Buffer.alloc(want.length)))
    const ret = base+112
    assert.equal(k['laser_web_'+name](...argv,ret),0,name)
    const mem = Buffer.from(k.memory.buffer)
    if (typeof want==='boolean') assert.equal(mem[ret],+want)
    else if (typeof want==='number') assert.equal(mem.readUInt32LE(ret),want,name)
    else {
        assert.equal(Number(mem.readBigInt64LE(ret)),want.length,name)
        assert.deepEqual(mem.subarray(ptr,data),want,name)
    }
    calls++
}
if (process.argv[3]==='policy') {
    policies()
} else {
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
}
console.log(calls)

function policies() {
    const counts={}
    const check=(name,args,want)=>{
        invoke('publication_'+name,args,want)
        counts[name]=(counts[name]??0)+1
    }
    const word=n=>{const b=Buffer.alloc(4); b.writeUInt32LE(n); return b}
    const file=(name,bytes)=>Buffer.concat([word(Buffer.byteLength(name)),Buffer.from(name),
        word(Buffer.byteLength(bytes)),Buffer.from(bytes)])
    const empty=Buffer.alloc(0)
    check('notes',[Buffer.from('B'),Buffer.from('web.ts-check-skippedAL'),
        Uint32Array.of(20,21,22),1,Buffer.from('C')],Buffer.from('B\nwarning: AC\nwarning: L'))
    check('page',[Buffer.from('Vx'),Uint32Array.of(0,0,0,0,0,0,0,0,0,0,0,1,2,2),
        0,0,0,empty,empty,1,Buffer.from('app'),empty,0,empty,empty,0,
        new Uint32Array(),empty,empty,0,0,0,new Uint32Array(14)],
        Buffer.from('<style>@scope (#app){:scope{font:1rem system-ui,sans-serif}}</style>Vx'))
    {
        const k=new WebAssembly.Instance(binary).exports
        const options=k.memory.grow(1)*65536
        const job=options+16, dev=job+68, census=dev+12, embed=census+84
        const tag=embed+8,dst=tag+8,ret=dst+8
        const mem=Buffer.from(k.memory.buffer)
        mem.writeUInt32LE(1,options)
        mem.writeUInt32LE(2,options+4)
        const transition=(name,...args)=>{
            assert.equal(k['laser_web_publication_'+name](...args),0,name)
            counts[name]=(counts[name]??0)+1
            calls++
        }
        for(const failed of [0,1]) {
            transition('cached',options,failed,dev,job)
            assert.equal(mem.readUInt32LE(job+28),failed)
            assert.equal(mem.readUInt32LE(dev+4),0)
            transition('release_cache',job,dev,failed,1,ret)
            assert.equal(mem[ret],1)
            assert.equal(mem.readUInt32LE(dev+4),1-failed)
        }
        mem.writeUInt32LE(ret+8,tag)
        mem.writeUInt32LE(ret+8,dst)
        mem.writeUInt32LE(128,dst+4)
        transition('embed_request',options,embed,1,tag,census,job,dst,ret)
        assert.equal(mem.readBigInt64LE(ret),0n)
        assert.equal(mem.readUInt32LE(census+44),1)
        mem.writeUInt32LE(1,options+12)
        transition('embed_request',options,embed,0,tag,census,job,dst,ret)
        assert.equal(mem.toString('utf8',ret+8,ret+8+Number(mem.readBigInt64LE(ret))),
            '--embed cannot be combined with --fragment')
    }
    const key=file('a','')
    const body=file('a',Buffer.from([0,255]))
    const old=file('404.html','')
    check('collect',[body,Buffer.from('cold'),file('/','a'),file('a','ok'),1,1,0,Uint32Array.of(0)],
        Buffer.concat([file('a','ok'),file('routes.json','{"/":"a"}'),key]))
    check('collect',[empty,empty,empty,body,0,0,1,Uint32Array.of(0)],body)
    const controls=String.fromCharCode(...Array.from({length:32},(_,i)=>i))
    check('collect',[empty,empty,file(controls,controls),empty,0,1,0,Uint32Array.of(0)],
        file('routes.json',JSON.stringify({[controls]:controls})))
    check('seal',[file('a','x'),key,empty,empty,0,Uint32Array.of(0)],file('a','x</body></html>'))
    check('seal',[body,key,empty,Buffer.from('root'),1,Uint32Array.of(0)],body)
    check('missing',[old,Buffer.from('en'),0,0],old)
    check('missing',[empty,Buffer.from('en'),0,0],file('404.html',
        '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Not found</title>'+
        '<meta name="viewport" content="width=device-width,initial-scale=1"><link rel="icon" href="data:,">'+
        '<style>body{margin:0;font:1rem system-ui,sans-serif}</style></head><body><h1>Not found</h1></body></html>'))
    check('provenance',[empty,Buffer.from('h'),empty,empty,1,0],
        file('provenance.json','{"version":1,"inputs_sha256":"h","elements":{}}'))
    const bits=(mask,n)=>Array.from({length:n},(_,i)=>(mask>>>i)&1)
    for (const [line] of rows('policy')) {
        const [op,...fields]=line.split(' ')
        const want=+fields.pop()
        const mask=+fields.pop()
        if (op==='r') check('regions',[+fields[0],...bits(mask,17)],want)
        else if (op==='c') check('cover',bits(mask,8),want)
        else if (op==='f') check('fallback',bits(mask,4),want)
        else assert.fail(op)
    }
    for (const [kind,...fields] of rows('entries')) {
        if (kind==='u') {
            const [fragment,present,tag,text]=fields
            const f=+(fragment==='true'), p=+(present==='true'), bytes=Buffer.from(tag,'hex')
            check('embed_usage',[f,p,bytes],Buffer.from(text,'hex'))
            check('embed_policy',[1,f,p,0,1,bytes],text.length?0xffffffff:1)
        } else if (kind==='d') {
            const [names,want]=fields
            let n=0
            const ids=names.split(',').map(id=>Buffer.from(id))
            const ends=Uint32Array.from(ids,id=>n+=id.length)
            check('summary',[Buffer.concat(ids),ends,Buffer.alloc(ids.length,1)],Buffer.from(want,'hex'))
        } else {
            assert.equal(kind,'o')
            const [ok,published,digest]=fields.map(s=>s==='true')
            const k=new WebAssembly.Instance(binary).exports
            const options=k.memory.grow(1)*65536
            // repr(C) layout of WebBuild, WebPublication, WebCensus and
            // WebPrepared from the generated bindings, all widths fixed.
            const job=options+16, census=job+68, draft=census+84, ret=draft+64
            const mem=Buffer.from(k.memory.buffer)
            mem.writeUInt32LE(1,options)
            mem.writeUInt32LE(2,options+4)
            mem[options+8]=1
            mem.writeUInt32LE(3,census)
            for (let i=0;i<16;i++) mem.writeUInt32LE(i+1,draft+4*i)
            const transition=(name,...args)=>{
                assert.equal(k['laser_web_'+name](...args),0,name)
                counts[name]=(counts[name]??0)+1
                calls++
            }
            transition('build_in_session',options,3,1,job)
            transition('publication_finish',job,census,draft,0,+!ok,ret)
            assert.equal(mem.readUInt32LE(ret),ok?2:4)
            if (ok) {
                transition('publication_publish',job,1,ret)
                assert.equal(mem[ret],1)
            }
            assert.equal(mem.readUInt32LE(job+56)===3,published)
            assert.equal(mem.readUInt32LE(job+60)!==0,digest)
        }
    }
    for (const [line] of rows('identity')) {
        const [flags,want]=line.split(' ')
        check('identity',[
            Buffer.from('app.json{}b\x80\x00','latin1'),Uint32Array.of(8,10,11,13),
            Buffer.from('assets'),Buffer.from(flags&32?'wasm':''),Buffer.from([0,1,255]),
            Buffer.from('{}'),Buffer.from('mount'),...bits(flags,5)
        ],Buffer.from(want,'hex'))
    }
    assert.equal(calls,Object.values(counts).reduce((sum,n)=>sum+n,0))
    const report={compiler_pin:process.env.K_PIN, rust_pin:process.env.EXACT3_PIN, calls, counts}
    writeFileSync(process.env.TMPDIR+'/wasm-policy.json',JSON.stringify(report,null,2)+'\n')
}
