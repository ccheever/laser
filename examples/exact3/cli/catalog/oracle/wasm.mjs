import assert from 'node:assert/strict'
import fs from 'node:fs'
const read = file => fs.readFileSync(new URL(file, import.meta.url))
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(32)*65536
const mem=Buffer.from(k.memory.buffer), result=base+128
const start=i=>base+512+131072*i
function slice(i,size,buf){
    const p=base+8*i
    mem.writeUInt32LE(start(i),p)
    mem.writeUInt32LE(size,p+4)
    if(buf) buf.copy(mem,start(i))
    return p
}
const loan=(i,buf)=>slice(i,buf.length,buf)
function pack(args){
    const parts=args.map(s=>Buffer.from(s))
    const b=Buffer.alloc(4+8*parts.length+parts.reduce((n,p)=>n+p.length,0))
    b.writeUInt32LE(args.length)
    let i=4+4*args.length
    parts.forEach((p,j)=>{
        b.writeUInt32LE(i,4+j*4)
        b.writeUInt32LE(p.length,i)
        p.copy(b,i+4)
        i+=4+p.length
    })
    return b
}
let calls=0
function invoke(name,...args){
    mem.fill(0,result,result+8)
    assert.equal(k['laser_xcli_'+name](...args,result),0,name)
    calls++
    return Number(mem.readBigInt64LE(result))
}
// The table importer returns 2 and the offending byte in the low word.
for (const [src,at] of [['a = ?',4],['bad = [',7]]){
    const status=k.laser_dg_compile(16,loan(0,Buffer.from(src)),slice(1,0),
        slice(2,1024),slice(3,1024),slice(4,1024),slice(5,1024),slice(6,1024),result)
    assert.equal(status,0)
    assert.equal(mem.readBigUInt64LE(result),8589934592n+BigInt(at),src)
    calls++
}
const [version,envelope,verbs,diagnostics]=JSON.parse(read('meta.json'))
const g=loan(0,read('../../oracle/grammar.bin'))
assert.equal(mem.readUInt32LE(start(0)+mem.readUInt32LE(start(0)+4)),verbs)
for(const item of read('cases.jsonl').toString().trim().split('\n')){
    const [name,args,target,expected]=JSON.parse(item)
    const n=invoke('line',loan(1,pack(args)),slice(2,8192))
    const input=slice(2,n)
    const buf=loan(3,Buffer.from(target??''))
    const parameters=name==='version'
        ?[g,loan(3,Buffer.from(version)),envelope,diagnostics]
        :[g,input,buf,Number(target!==null),slice(4,128),slice(5,8192)]
    if(name==='help'){
        if(expected[0]===0){
            const required=Buffer.from(expected).readUInt32LE(8+Buffer.from(expected).readUInt32LE(4))
            assert.equal(invoke(name,...parameters.slice(0,-1),slice(5,required-1),slice(6,expected.length)),-1)
            assert.equal(invoke(name,...parameters.slice(0,-1),slice(5,required),slice(6,expected.length)),expected.length)
            slice(5,8192)
        }else{
            assert.equal(invoke(name,...parameters.slice(0,-2),slice(4,0),slice(5,8192),slice(6,expected.length)),-1)
            slice(4,128)
        }
    }
    for(const size of [0,expected.length-1,expected.length]){
        const len=invoke(name,...parameters,slice(6,size))
        assert.equal(len,size<expected.length?-1:expected.length,JSON.stringify(args))
    }
    assert.deepEqual(mem.subarray(start(6),start(6)+expected.length),Buffer.from(expected))
}
const table=mem.readUInt32LE(start(0)+4)
const rowAt=i=>mem.readUInt32LE(start(0)+table+4+i*4)
for(const name of ['input','output']){
    const cases=read(name+'.jsonl').toString().trimEnd().split('\n')
    assert.equal(cases.length,verbs)
    for(const [i,expected] of cases.entries()){
        const row=rowAt(i)
        const p=[g,row]
        if(name==='output') p.push(slice(1,32768),slice(2,16384),slice(3,32768))
        const want=Buffer.from(expected)
        const size=invoke(name,...p,slice(6,16384))
        if(size!==want.length || !mem.subarray(start(6),start(6)+size).equals(want)){
            if(size>0){
                const actual=mem.subarray(start(6),start(6)+size)
                let at=0
                while(at<size&&actual[at]===want[at])at++
                console.error('diff',at,actual.subarray(Math.max(0,at-20),at+70).toString(),want.subarray(Math.max(0,at-20),at+70).toString())
            }
            assert.fail('schema '+name+' '+i+' got '+size+' expected '+want.length)
        }
        for(const n of [0,want.length-1]) assert.equal(invoke(name,...p,slice(6,n)),-1)
    }
}
// Project alternate typed row schemas without changing the shared table.
const original=read('../../oracle/grammar.bin')
const firstRow=rowAt(0)
const override=(output,refused)=>{
    const raw=Buffer.concat([original,Buffer.alloc(1024)])
    let at=original.length
    for(const [slot,t] of [[56,output],[60,refused]]){
        raw.writeUInt32LE(t===null?0:at,firstRow+slot)
        if(t===null)continue
        const bytes=Buffer.from(t)
        raw.writeUInt32LE(bytes.length,at)
        bytes.copy(raw,at+4)
        at+=4+bytes.length
    }
    return loan(0,raw.subarray(0,at))
}
const generate=(output,refused=null,tape=32768,result=16384,doc=32768)=>
    invoke('output',override(output,refused),firstRow,slice(1,tape),slice(2,result),slice(3,doc),slice(6,16384))
for(const [doc,refused,code,message] of JSON.parse(read('invalid.json'))){
    assert.equal(generate(doc,refused),code,doc)
    const expected=Buffer.from(message)
    const error=(cap,limit=512)=>invoke('schema_error',override(doc,refused),firstRow,slice(1,32768),slice(2,16384),slice(5,limit),slice(6,cap))
    assert.equal(error(expected.length-1),-1,doc)
    assert.equal(error(expected.length),expected.length,doc)
    assert.deepEqual(mem.subarray(start(6),start(6)+expected.length),expected,doc)
    if(code!==-3){
        const f=mem.subarray(start(5),start(5)+512)
        const text=i=>f.subarray(i+4,i+4+f.readUInt32LE(i)).toString()
        const msg=f.readUInt32LE(8)
        assert.equal(text(f.readUInt32LE(4))+' is not JSON: '+text(msg),message)
        const source=Buffer.from(code===-2?doc:refused)
        const [,line,col]=message.match(/ at line (\d+) column (\d+)$/)
        let end=0
        for(let i=1;i<Number(line);i++)end=source.indexOf(10,end)+1
        end+=Number(col)
        assert.deepEqual([f.readUInt32LE(12),f.readUInt32LE(16)],
            [message.includes('EOF while')?end:end-1,end],message)
        const need=msg+4+f.readUInt32LE(msg)
        for(const cap of [0,23,msg+3,need-1])assert.equal(error(expected.length,cap),-1,doc)
        assert.equal(error(expected.length,need),expected.length,doc)
    }
}
// Calling the error projector on a valid row must not invent a panic.
for(const refused of [null,'{}','false','null']){
    const valid=(cap)=>invoke('schema_error',override('{}',refused),firstRow,slice(1,cap),slice(2,16384),slice(5,512),slice(6,512))
    assert.equal(valid(1),-1)
    assert.equal(valid(2),-2)
}
const deep = '['.repeat(127)+'0'+']'.repeat(127)
for(const [source,alt] of [[deep,deep],['{"$defs":{"a":4,"input":null,"z":5}}',deep]]){
    const size=generate(source,alt)
    assert(size>0)
    const raw=mem.subarray(start(6),start(6)+size)
    const value=JSON.parse(raw)
    const nested=value.properties.result.anyOf
    assert.equal(JSON.stringify(nested[2]),deep)
    if(source===deep)assert.equal(JSON.stringify(nested[1]),deep)
    else {
        assert.equal(value.$defs.a,4)
        assert.equal(value.$defs.z,5)
        assert.equal(value.$defs.input.type,"object")
    }
    const slots=n=>invoke('value_tokens',slice(6,size),slice(8,n))
    const used=slots(32768)
    assert(used>0)
    assert.equal(slots(used-1),-1)
    assert.equal(slots(used),used)
}
assert.equal(generate('{'),-2)
assert.equal(generate('{}','['),-4)
assert.equal(generate('{"$defs":{"record":{}}}'),-3)
assert.equal(generate('{"$defs":{"range":{}}}'),-3)
assert.equal(generate('{"$defs":{"fix":{}}}'),-3)
assert.equal(generate('{}',null,0),-1)
assert.equal(generate('{}',null,32768,1),-1)
assert.equal(generate('{}',null,32768,4,0),-1)
for(const [s,want] of [
    ['false',false],['null',null],['[1]',[1]],['{"$defs":3}',{}],
    ['{"$defs":{},"x":2}',{x:2}],['{"$comment":0,"$defs":{}}',{$comment:0}],
    ['{"$defs":{},"a":3,"a":4}',{a:4}],
    ['{"$defs":{"input":false,"custom":true}}',{}]
]){
    const size=generate(s)
    assert(size>0,s)
    const schema=JSON.parse(mem.subarray(start(6),start(6)+size))
    assert.deepEqual(schema.properties.result.anyOf,[{type:"null"},want])
    assert.equal(schema.$defs.input.type,"object")
    if(s.includes('custom'))assert.equal(schema.$defs.custom,true)
}
assert.equal(invoke('quote_probe',loan(9,Buffer.from('a')),slice(6,2)),-1)
assert.equal(invoke('quote_probe',loan(9,Buffer.from('a')),slice(6,3)),3)
loan(0,original)
const packed=read('ops.bin')
const queries=JSON.parse(read('ops.json'))
const rowScratch=()=>[slice(4,32768),slice(5,16384),slice(6,32768)]
let offset=0
for(const [args,target,at,len] of queries){
    assert.equal(at,offset)
    offset+=len
    const want=packed.subarray(at,offset)
    const n=invoke('line',loan(1,pack(args)),slice(2,8192))
    const params=[g,slice(2,n),loan(3,Buffer.from(target??'')),Number(target!==null),...rowScratch()]
    for(const cap of [0,len-1,len]){
        const size=invoke('operations',...params,slice(9,cap))
        assert.equal(size,cap===len?len:-1,JSON.stringify(args)+' got '+size+' expected '+len+' cap '+cap)
    }
    const actual=mem.subarray(start(9),start(9)+len)
    if(!actual.equals(want)){
        let at=0
        while(at<len&&actual[at]===want[at])at++
        console.error('diff',at,actual.subarray(Math.max(0,at-20),at+70).toString(),want.subarray(Math.max(0,at-20),at+70).toString())
        assert.fail('ops '+JSON.stringify(args))
    }
}
assert.equal(offset,packed.length)
const rows=JSON.parse(packed.subarray(8,8+packed.readUInt32LE(4))).operations
assert.equal(rows.length,verbs)
for(const [i,row] of rows.entries()){
    const n=invoke('row',g,rowAt(i),...rowScratch(),slice(9,32768))
    assert(n>0)
    assert.deepEqual(JSON.parse(mem.subarray(start(9),start(9)+n)),row)
    assert.equal(invoke('row',g,rowAt(i),...rowScratch(),slice(9,n-1)),-1)
}
const flags=Buffer.from(JSON.stringify(JSON.parse(read('input.jsonl').toString().split('\n')[0]).properties.flags))
const requiredAt=flags.indexOf('"required":[')+'"required":['.length
assert.equal(invoke('field_probe',g,rowAt(0),0,slice(6,requiredAt+1)),-1)
const hosted=rows.findIndex(r=>r.hosts.length>0)
assert(hosted>=0)
assert.equal(invoke('field_probe',g,rowAt(hosted),1,slice(6,9)),-1)
{
const packed=read('explain.bin')
const queries=JSON.parse(read('explain.json'))
let offset=0
for(const [args,target,at,len] of queries){
    assert.equal(at,offset)
    offset+=len
    const want=packed.subarray(at,offset)
    const n=invoke('line',loan(1,pack(args)),slice(2,8192))
    const params=[slice(2,n),loan(3,Buffer.from(target??'')),Number(target!==null),slice(4,16384),slice(5,65536),slice(6,32768),slice(7,32768)]
    for(const cap of [0,len-1,len]){
        const size=invoke('explain',...params,slice(9,cap))
        assert.equal(size,cap===len?len:-1,JSON.stringify(args)+' got '+size+' expected '+len+' cap '+cap)
    }
    const actual=mem.subarray(start(9),start(9)+len)
    if(!actual.equals(want)){
        let at=0
        while(at<len&&actual[at]===want[at])at++
        console.error('diff',at,actual.subarray(Math.max(0,at-20),at+70).toString(),want.subarray(Math.max(0,at-20),at+70).toString())
        assert.fail('explain '+JSON.stringify(args))
    }
}
assert.equal(offset,packed.length)
}
assert.equal(invoke('flags_probe',g,slice(6,12)),-1)
const fullArgs=loan(1,pack(['ops']))
const fullLine=slice(2,invoke('line',fullArgs,slice(2,8192)))
const allRows=()=>invoke('operations',g,fullLine,slice(3,0),0,...rowScratch(),slice(9,524288))
override('{',null)
assert.equal(allRows(),-2)
loan(0,original)
const budget=mem.readUInt32LE(start(0)+20)
mem.writeBigUInt64LE(0xffffffffffffffffn,start(0)+budget+4)
const changed=allRows()
assert(changed>0)
assert(mem.subarray(start(9),start(9)+changed).includes(Buffer.from('"help_bytes":18446744073709551615')))
loan(0,original)
for(const bytes of [[0,255],[226,128,65],[240,144,144],[192,128],[234,140,128]]){
    const raw=Buffer.from(bytes)
    const want=Buffer.from(raw.toString('utf8'))
    assert.equal(invoke('git_text',loan(3,raw),slice(6,want.length)),want.length)
    assert.deepEqual(mem.subarray(start(6),start(6)+want.length),want)
    assert.equal(invoke('lossy_probe',loan(3,raw),slice(6,want.length)),want.length)
    assert.deepEqual(mem.subarray(start(6),start(6)+want.length),want)
    assert.equal(invoke('lossy_probe',loan(3,raw),slice(6,want.length-1)),-1)
}
const file=Buffer.from([1,0,0,0,97,1,0,0,0,98])
const fileResult=Buffer.from('[{"path":"a","text":"b"}]')
for(let cap=0;cap<=fileResult.length;cap++){
    assert.equal(invoke('files_probe',loan(3,file),slice(7,128),slice(9,cap)),cap===fileResult.length?cap:-1)
}
assert.deepEqual(mem.subarray(start(9),start(9)+fileResult.length),fileResult)
{
    const name='cli.missing-verb'
    const n=invoke('line',loan(1,pack(['explain',name])),slice(2,8192))
    let lo=0,hi=16384
    while(lo+1<hi){
        const m=(lo+hi)>>1
        const code=invoke('explain',slice(2,n),loan(3,Buffer.from(name)),1,slice(4,m),slice(5,65536),slice(6,32768),slice(7,32768),slice(9,65536))
        if(code<0){ assert.equal(code,-1); lo=m }else hi=m
    }
}
{
    const data=read('tables.bin')
    const rows=JSON.parse(read('tables.json'))
    const table=(src,unix,cap,events=65536,bytes=131072)=>invoke('catalog',
        loan(0,src),Number(unix),slice(2,events),slice(5,bytes),slice(9,cap))
    for(const [name,unix,at,n,size] of rows){
        const src=data.subarray(at,at+n),want=data.subarray(at+n,at+n+size)
        const actual=table(src,unix,size)
        if(actual===-2 || actual===-3){
            assert.equal(want.readUInt32LE(0),1,name)
            const error=(cap,limit=4096)=>invoke('build_table',loan(0,src),Number(unix),slice(2,65536),slice(5,131072),slice(8,limit),slice(9,cap))
            assert.equal(error(size),size,name)
            assert.deepEqual(mem.subarray(start(9),start(9)+size),want,name)
            const f=mem.subarray(start(8),start(8)+4096)
            const text=i=>f.subarray(i+4,i+4+f.readUInt32LE(i)).toString()
            assert.equal(text(f.readUInt32LE(4)),'tables/operations.toml')
            const msg=f.readUInt32LE(8)
            assert.equal('error: tables/operations.toml does not parse: '+text(msg)+'\n',want.subarray(4).toString())
            const span=[f.readUInt32LE(12),f.readUInt32LE(16)]
            assert(span[0]<=span[1] && span[1]<=n,name)
            if(name==='syntax')assert.deepEqual(span,[n,n])
            if(name==='unknown root')assert.deepEqual(span,[0,5])
            if(name==='negative')assert.deepEqual(span,[src.indexOf('-1'),src.indexOf('-1')+2])
            const need=msg+4+f.readUInt32LE(msg)
            assert.equal(error(size-1),-1,name)
            for(const cap of [0,19,msg+3,need-1])assert.equal(error(size,cap),-1,name)
            assert.equal(error(size,need),size,name)
            continue
        }
        if(actual!==size || !mem.subarray(start(9),start(9)+size).equals(want)){
            const a=mem.subarray(start(9),start(9)+Math.max(actual,0))
            const at=want.findIndex((b,j)=>a[j]!==b)
            console.error(name,actual,size,at,a.subarray(at,at+90).toString(),want.subarray(at,at+90).toString())
        }
        assert.equal(actual,size,name)
        assert.deepEqual(mem.subarray(start(9),start(9)+size),want,name)
        assert.equal(table(src,unix,size-1),-1,name)
    }
    // The pinned toml::de::Error::span() is absent only at depth 81.
    for(const [depth,first,end] of [[79,0,1],[80,0,1],[81,0xffffffff,0xffffffff],[82,162,163]]){
        const src=Buffer.from(Array(depth).fill('x').join('.')+'=1')
        const size=invoke('build_table',loan(0,src),1,slice(2,65536),slice(5,131072),slice(8,4096),slice(9,4096))
        assert(size>4)
        assert.equal(mem.readUInt32LE(start(9)),1)
        assert.equal(mem.readUInt32LE(start(8)+12),first)
        assert.equal(mem.readUInt32LE(start(8)+16),end)
        if(depth===81)assert.equal(mem.subarray(start(9)+4,start(9)+size).toString(),
            'error: tables/operations.toml does not parse: recursion limit\n\n')
    }
    const bad=Buffer.from([97,61,34,255,34])
    const error=Buffer.from("error: tables/operations.toml does not parse: invalid UTF-8\n\n")
    assert.equal(invoke('build_table',loan(0,bad),1,slice(2,65536),slice(5,131072),slice(8,256),slice(9,256)),error.length+4)
    assert.equal(mem.readUInt32LE(start(9)),1)
    assert.equal(mem.readUInt32LE(start(8)+12),3)
    assert.equal(mem.readUInt32LE(start(8)+16),3)
    assert.deepEqual(mem.subarray(start(9)+4,start(9)+4+error.length),error)
    const [,,at,n]=rows[2]
    const minimum=data.subarray(at,at+n)
    assert.equal(table(Buffer.from(minimum.toString().replace('verbs=1','verbs=-1')),1,4096),-3)
    assert.equal(table(Buffer.from('extra=true\n'+minimum.toString()),1,4096),-3)
    const expected=data.subarray(at+n,at+n+rows[2][4])
    assert.equal(table(minimum,1,expected.indexOf('exact_diag::ids::')+1),-1)
    const host=Buffer.from('&["web"]')
    assert.equal(invoke('list_probe',loan(0,minimum),slice(2,65536),slice(5,131072),slice(9,host.length)),host.length)
    assert.deepEqual(mem.subarray(start(9),start(9)+host.length),host)
    assert.equal(table(minimum,1,4096,1),-1)
    assert.equal(table(minimum,1,4096,65536,minimum.length-1),-1)
    assert.equal(table(Buffer.from('bad = ['),1,4096),-2)
    assert.equal(table(Buffer.from('hosts = []'),1,4096),-3)
    assert.equal(table(Buffer.from(minimum.toString().replace('verb=', 'extra=true\nverb=')),1,4096),-3)
}
{
    const root=loan(0,Buffer.from('ROOT'))
    const meta=(win,msvc,log,cap)=>invoke('metadata',root,Number(win),Number(msvc),loan(1,log),slice(9,cap))
    const attached=['rev-parse\0HEAD','symbolic-ref\0--quiet\0HEAD']
    for(const f of ['HEAD','packed-refs','refs/heads/sample']){
        attached.push('rev-parse\0--path-format=absolute\0--git-path\0'+f,'ROOT/.git/'+f)
    }
    for(const [name,win,msvc,history,text] of JSON.parse(read('metadata.json'))){
        const log=Buffer.from(history)
        let at=0,seq=0
        while(at<log.length){
            const n=meta(win,msvc,log.subarray(0,at),4096)
            const req=attached[seq++]
            assert.equal(n,4+req.length)
            assert.equal(mem.readUInt32LE(start(9)),req.startsWith('ROOT/')?2:1)
            assert.equal(mem.subarray(start(9)+4,start(9)+n).toString(),req)
            at+=5+log.readUInt32LE(at+1)
        }
        const want=Buffer.concat([Buffer.alloc(4),Buffer.from(text)])
        assert.equal(meta(win,msvc,log,want.length-1),-1)
        assert.equal(meta(win,msvc,log,want.length),want.length)
        assert.deepEqual(mem.subarray(start(9),start(9)+want.length),want)
    }
    const first=Buffer.from([1,3,0,0,0,32,97,10])
    const fail=Buffer.alloc(5)
    const log=Buffer.concat([first,fail,fail,fail])
    const cargo=Buffer.from('cargo:rustc-env=EXACT_SOURCE_REVISION=a\ncargo:rerun-if-changed=ROOT/tables/operations.toml\n')
    assert.equal(meta(false,false,log,4096),cargo.length+4)
    assert.deepEqual(mem.subarray(start(9)+4,start(9)+4+cargo.length),cargo)
    const empty=Buffer.from('cargo:rerun-if-changed=tables/operations.toml\n')
    assert.equal(invoke('metadata',slice(0,0),0,0,loan(1,fail),slice(9,4096)),empty.length+4)
    loan(0,Buffer.from('ROOT'))
    for(const log of [[2],[2,0,0,0,0],[1],[0,1,0,0,0],[0,0,0,0,0,1],[...first,...fail,1]]){
        assert.equal(meta(false,false,Buffer.from(log),1024),-2)
    }
}
console.log(calls)
