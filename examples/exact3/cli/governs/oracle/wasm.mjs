// Feed the public slice ABI, with disjoint wasm32 descriptor and data areas.
import fs from "node:fs"
import assert from "node:assert/strict"
const tmp = process.env.TMPDIR
const {instance:{exports:k}} = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]??tmp+"/all.wasm"))
k.memory.grow(40)
const mem=Buffer.from(k.memory.buffer)
const base=k.__heap_base.value
function loan(index,offset,n,data) {
    const desc=base+index*8, start=base+128+offset
    assert(!data || data.length<=n)
    mem.writeUInt32LE(start,desc)
    mem.writeUInt32LE(data?.length??n,desc+4)
    if(data)data.copy(mem,start)
    return desc
}
const ret=base+48
const data=offset=>base+128+offset
const bytes=x=>Buffer.from(x)
const json=x=>bytes(JSON.stringify(x))
function host(files,op,path){
    const name=path.replace(/^\/repo\/?/,"")
    const file=files[name]
    const prefix=name?name+"/":""
    const entries=new Map()
    for(const [key,value] of Object.entries(files)){
        if(!key.startsWith(prefix)||key===name)continue
        const part=key.slice(prefix.length).split("/")
        entries.set(part[0],part.length>1||value===null?2:1)
    }
    const dir=entries.size!==0||name===""||file===null||name===".git"&&file!==undefined
    const err=()=>[dir?2:1,bytes(dir?"Is a directory (os error 21)":"No such file or directory (os error 2)")]
    if(op===1)return file==null?err():[0,bytes(file)]
    if(op===2){
        if(!dir&&file!==undefined)return [2,bytes("Not a directory (os error 20)")]
        return dir?[0,json([...entries].map(([n,k])=>[k,n]))]:err()
    }
    if(op===3)return [dir?2:file!==undefined?1:0,bytes("")]
    // git, as recorded from the real commands when a vector carries them
    // (`git`); otherwise no work tree above, and ls-files in files[".git"].
    if(op===4)return git?.prefix?[git.prefix[0],bytes(git.prefix[1])]:[128,bytes("")]
    if(op===5)return [git.ignored,bytes("")]
    if(op===6)return [0,bytes(git?.ls??files[".git"])]
    if(op===7)return [0,bytes("")]
    throw Error("unhandled request "+op)
}
function step(cmd,rc,input) {
    const result=k.laser_gv_step(cmd,rc,loan(0,0,65536,input),loan(1,65536,32768),
        loan(2,327680,65536),loan(3,393216,16384),loan(4,458752,65536),ret)
    assert.equal(result,0)
    const n=mem.readUInt32LE(ret), op=mem.readUInt32LE(ret+4)
    assert(n<=65536)
    return [op,Buffer.from(mem.subarray(data(458752),data(458752)+n))]
}
let git
const traces=[]
let index=0,steps=0
for(const line of fs.readFileSync("oracle/vectors.jsonl","utf8").trim().split("\n")){
    const [kind,arg,expected]=JSON.parse(line)
    git=arg?.git
    const trace=[]
    try{
        mem.fill(0,data(65536),data(458752))
        if(kind==="scan"){
            assert.equal(k.laser_gv_scan(loan(0,0,65536,bytes(arg)),loan(1,65536,256),ret),0)
            const values=Array.from({length:mem.readUInt32LE(ret)},(_,i)=>mem.readUInt32LE(data(65536)+4*i))
            assert.deepEqual(values,expected)
        }else if(kind==="pattern"){
            const values=expected.map((_,op)=>{
                assert.equal(k.laser_gv_matches(loan(0,0,4096,bytes(arg[0])),loan(1,4096,4096,bytes(arg[1])),op,ret),0)
                return !!mem[ret]
            })
            assert.deepEqual(values,expected)
        }else{
            const ops=kind==="trace"?arg.ops:[[kind,arg]]
            let answer
            // An op may carry the files as they are when it runs (a third
            // element); otherwise every op sees arg.files.
            for(const [command,x,now] of ops){
                let cmd=command, rc=0, input=json(x)
                for(;;){
                    const [op,out]=step(cmd,rc,input)
                    assert(trace.length<200)
                    trace.push([cmd,rc,input.toString("hex"),op,out.toString("hex")])
                    if(!op){answer=JSON.parse(out);break}
                    ;[rc,input]=host(now??arg.files,op,out.toString())
                    cmd=0
                }
            }
            assert.deepEqual(answer,expected)
        }
    } catch (error){
        console.error("case",index,kind,JSON.stringify(arg).slice(0,180),trace.map(x=>[x[0],x[1],x[3],Buffer.from(x[4],"hex").toString().slice(0,45)]))
        throw error
    }
    traces.push(trace)
    steps+=trace.length
    index++
}
if(!process.argv[2])fs.writeFileSync(tmp+"/traces.json",JSON.stringify(traces))
console.log(JSON.stringify({vectors:index,steps}))
