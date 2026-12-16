// Feed the public slice ABI, with disjoint wasm32 descriptor and data areas.
import fs from "node:fs"
import assert from "node:assert/strict"
const tmp = process.env.TMPDIR
const {instance:{exports:k}} = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]??tmp+"/all.wasm"))
let mem=Buffer.from(k.memory.buffer)
const base=k.__heap_base.value
// Loans: input, words (u64), bytes, events (u32), output. K asks for more
// with ~0; the runner then doubles every loan and starts the command again,
// as the Rust adapter does.
const BASE=[65536,32768,65536,16384,65536], WIDTH=[1,8,1,4,1]
let scale=1, offsets=[]
function layout(){
    let at=0
    offsets=BASE.map((n,i)=>{const o=at; at+=n*scale*WIDTH[i]; return o})
    const need=base+128+at-k.memory.buffer.byteLength
    if(need>0)k.memory.grow(Math.ceil(need/65536))
    mem=Buffer.from(k.memory.buffer)
}
layout()
// Doubling keeps each loan's contents at its start, zero beyond, as the
// adapter's `Vec::resize` does: the workspace a trace's op 15 published
// survives a later command's growth.
function grow(){
    const old=offsets.map((o,i)=>Buffer.from(mem.subarray(data(o),data(o)+BASE[i]*scale*WIDTH[i])))
    scale*=2; layout()
    old.forEach((x,i)=>{mem.fill(0,data(offsets[i]),data(offsets[i])+BASE[i]*scale*WIDTH[i]); x.copy(mem,data(offsets[i]))})
}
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
// The file system a vector describes: `files` maps paths from the root to
// text (null for a directory); "@links" lists symlinks, which a listing
// reports as such and a read or stat follows. Paths are read as the OS
// reads them: `.` and empty components are dropped and `..` climbs.
function resolve(path){
    const parts=[]
    for(const c of path.split("/")){
        if(c===""||c===".")continue
        if(c==="..")parts.pop()
        else parts.push(c)
    }
    return parts.join("/")
}
// A vector marked `disk` runs on the pinned Rust tree itself ($RUST_TREE,
// named `/repo`), served as oracle/adapter/host.rs serves it: reads,
// listings with each entry's own type, and stat following links. Nothing
// outside the tree is served.
const OS_ERRORS={ENOENT:[1,"No such file or directory (os error 2)"],EISDIR:[2,"Is a directory (os error 21)"],
    ENOTDIR:[2,"Not a directory (os error 20)"],EACCES:[2,"Permission denied (os error 13)"]}
function disk(op,raw){
    const root=Buffer.from(process.env.RUST_TREE)
    const text=raw.toString("latin1")
    const inside=text==="/repo"||text.startsWith("/repo/")||!text.startsWith("/")
    const path=inside?Buffer.concat([root,Buffer.from("/"),text.startsWith("/repo")?raw.subarray(5):raw]):null
    const fail=e=>{const x=OS_ERRORS[e.code];if(!x)throw e;return [x[0],bytes(x[1])]}
    if(op===3){
        if(!path)return [0,bytes("")]
        try{const m=fs.statSync(path);return [m.isDirectory()?2:m.isFile()?1:3,bytes("")]}catch{return [0,bytes("")]}
    }
    if(!path)return fail({code:"ENOENT"})
    if(op===1){try{return [0,fs.readFileSync(path)]}catch(e){return fail(e)}}
    if(op===2){
        try{
            const list=fs.readdirSync(path,{withFileTypes:true,encoding:"buffer"}).map(d=>{
                const name=Buffer.from(d.name)
                const value=Buffer.from(name.toString("utf8"),"utf8").equals(name)?name.toString("utf8"):[...name]
                return [d.isFile()?1:d.isDirectory()?2:3,value]
            })
            return [0,json(list)]
        }catch(e){return fail(e)}
    }
    throw Error("unhandled disk request "+op)
}
function host(files,op,path){
    const rooted=/^\/repo(\/|$)/.test(path)||!path.startsWith("/")
    const name=rooted?resolve(path.replace(/^\/repo\/?/,"")):"\0outside"
    const links=files["@links"]??{}
    const file=links[name]!==undefined?files[links[name]]:files[name]
    const prefix=name?name+"/":""
    const entries=new Map()
    for(const [key,value] of Object.entries(files)){
        if(key.startsWith("@")||!key.startsWith(prefix)||key===name)continue
        const part=key.slice(prefix.length).split("/")
        entries.set(part[0],part.length>1||value===null?2:links[key]!==undefined?3:1)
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
    while(input.length>BASE[0]*scale)grow()
    const n0=BASE.map(n=>n*scale)
    const result=k.laser_gv_step(cmd,rc,loan(0,offsets[0],n0[0],input),loan(1,offsets[1],n0[1]),
        loan(2,offsets[2],n0[2]),loan(3,offsets[3],n0[3]),loan(4,offsets[4],n0[4]),ret)
    assert.equal(result,0)
    const n=mem.readUInt32LE(ret), op=mem.readUInt32LE(ret+4)
    if(n===0xffffffff&&op===0xffffffff)return [-1,null]
    assert(n<=n0[4])
    return [op,Buffer.from(mem.subarray(data(offsets[4]),data(offsets[4])+n))]
}
// Integers beyond 2^53 compare exactly (JSON.parse alone would round them).
const parse=text=>JSON.parse(text,(key,v,c)=>typeof v==="number"&&!Number.isSafeInteger(v)&&/^-?\d+$/.test(c?.source??"")?BigInt(c.source):v)
// K's input is the bytes serde_json wrote: numbers keep their text (`-0.0`,
// `1e300`, integers past 2^53), as the adapter sends them.
class Raw{constructor(text){this.text=text}}
const parseRaw=text=>JSON.parse(text,(key,v,c)=>typeof v==="number"?new Raw(c.source):v)
const stringify=v=>v instanceof Raw?v.text:Array.isArray(v)?"["+v.map(stringify).join(",")+"]":
    v!==null&&typeof v==="object"?"{"+Object.entries(v).map(([k,x])=>JSON.stringify(k)+":"+stringify(x)).join(",")+"}":JSON.stringify(v)
let git
const traces=[], scales=[]
let index=0,steps=0
const failed=[]
for(const line of fs.readFileSync("oracle/vectors.jsonl","utf8").trim().split("\n")){
    const [kind,,expected]=parse(line)
    const arg=parseRaw(line)[1]
    git=JSON.parse(stringify(arg))?.git
    const trace=[]
    // Every vector starts from the base loans, as a new adapter session
    // does; `scales` records what each one grew to (replay.py sizes its
    // storage from it).
    if(scale!==1){scale=1;layout()}
    try{
        mem.fill(0,data(offsets[1]),data(offsets[4]))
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
            const ops=kind==="trace"?arg.ops:[[new Raw(String(kind)),arg]]
            const files=f=>f&&JSON.parse(stringify(f))
            // With `each`, Rust's answer to every op is compared, not only
            // the last. An op may carry the files as they are when it runs
            // (a third element); otherwise every op sees arg.files.
            ops.forEach(([command,x,now],i)=>{
                let cmd=Number(command.text), rc=0, input=bytes(stringify(x)), answer, start=trace.length
                for(;;){
                    const [op,out]=step(cmd,rc,input)
                    if(op<0){
                        // Short storage: grow, and replay this command from
                        // its first step (requests are reads).
                        grow(); trace.length=start
                        cmd=Number(command.text); rc=0; input=bytes(stringify(x)); continue
                    }
                    assert(arg?.disk||trace.length<4000)
                    if(!arg?.disk)trace.push([cmd,rc,input.toString("hex"),op,out.toString("hex")])
                    if(!op){answer=parse(out.toString());break}
                    ;[rc,input]=arg?.disk?disk(op,out):host(files(now??arg.files),op,out.toString("latin1"))
                    cmd=0
                }
                if(arg?.each)assert.deepEqual(answer,expected[i],`op ${i} (${command.text})`)
                else if(i===ops.length-1)assert.deepEqual(answer,expected)
            })
        }
    } catch (error){
        console.error("case",index,kind,JSON.stringify(arg,(k,v)=>typeof v==="bigint"?String(v):v).slice(0,180),trace.slice(-6).map(x=>[x[0],x[1],x[3],Buffer.from(x[4],"hex").toString().slice(0,45)]))
        // GV_ALL=1 lists every failing case (for development); the check
        // stops at the first.
        if(!process.env.GV_ALL)throw error
        console.error(String(error.message).slice(0,1500))
        failed.push(index)
    }
    traces.push(trace)
    scales.push(scale)
    steps+=trace.length
    index++
}
if(!process.argv[2])fs.writeFileSync(tmp+"/traces.json",JSON.stringify({traces,scales}))
if(failed.length){console.error("failed",failed.length,JSON.stringify(failed));process.exit(1)}
console.log(JSON.stringify({vectors:index,steps,scale:Math.max(...scales)}))
