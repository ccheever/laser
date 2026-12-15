import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const binary = readFileSync(process.argv[2])
const {instance:{exports:k}} = await WebAssembly.instantiate(binary)
const page = k.memory.grow(3)*65536
let calls=0
function call(fn,args,capacity,want){
    let ptr=page+128, d=page
    const ram=Buffer.from(k.memory.buffer)
    const slice=(len)=>{
        const p=d
        ram.writeUInt32LE(ptr,d)
        ram.writeUInt32LE(len,d+4)
        d+=8
        ptr+=len
        return p
    }
    const inputs=args.map(v=>{
        if(!Buffer.isBuffer(v))return v
        v.copy(ram,ptr)
        return slice(v.length)
    })
    const start=ptr, dst=slice(capacity), result=page+96
    ram.fill(0xaa,start,ptr+1)
    assert.equal(k["laser_web_"+fn](...inputs,dst,result),0)
    const bytes=Buffer.from(k.memory.buffer)
    const n=Number(bytes.readBigInt64LE(result))
    assert.equal(n,typeof want==="number"?want:want.length)
    if(n>=0)assert.deepEqual(bytes.subarray(start,start+n),want)
    assert.equal(bytes[ptr],0xaa)
    calls++
}
function check(name,args,want){
    call(name,args,want.length,want)
    if(want.length)call(name,args,want.length-1,-1)
}
function rows(name){
    return readFileSync("oracle/"+name+".txt","utf8").slice(0,-1).split("\n").map(r=>r.split(" "))
}
const hex=v=>Buffer.from(v,"hex")
for(const [bits,s] of rows("numbers"))check("css_number",[BigInt(bits)],Buffer.from(s))
for(const [mask,p,b,w] of rows("normalize"))check("css_normalize",[hex(p),hex(b),Number(mask)],hex(w))
call("css_normalize",[Buffer.of(255),Buffer.alloc(0),0],0,-2)
for(const [op,a,b,c] of rows("motion")){
    if(op==="style")check("css_motion_style",[Number(a),Buffer.from("a.λ[0]")],hex(c))
    if(op==="emit")check("motion_emit",[Number(a),Number(b)],hex(c))
    if(op==="event"){
        assert.equal(k.laser_web_css_motion_event(Number(a),page),0)
        assert.equal(Buffer.from(k.memory.buffer)[page],Number(c==="true"))
        calls++
    }
    if(op==="detect"){
        const ram=Buffer.from(k.memory.buffer)
        ;[page+16,1,page+20,1,Number(a),Number(b)].forEach((x,i)=>ram.writeUInt32LE(x,page+i*4))
        assert.equal(k.laser_web_css_motion_detect(page,page+8,page+24),0)
        assert.equal(ram.readUInt32LE(page+24),Number(c))
        calls++
    }
}
const names=["m_gp_cancel_pointer","m_gp_pointer","m_gp_register_dsl","m_gp_register_photo_drag","m_in","m_lower","m_out","memory"]
for (const [photo,seen,want] of rows("exports")){
    const ram=Buffer.from(k.memory.buffer)
    assert.equal(k.laser_web_css_motion_need(Number(photo),page),0)
    let need=ram.readUInt32LE(page)
    let index=0
    for(const [i,name] of names.entries()){
        if(photo==="0"&&(i===0||i===3))continue
        if(Number(seen)&(1<<index)){
            ram.writeUInt32LE(page+64,page)
            ram.writeUInt32LE(name.length,page+4)
            ram.write(name,page+64)
            assert.equal(k.laser_web_css_motion_seen(need,i===7?2:0,page,page+8),0)
            need=ram.readUInt32LE(page+8)
        }
        index++
    }
    check("css_motion_missing",[need],Buffer.from(want==="-"?"":want))
}
console.log(JSON.stringify({calls,bytes:binary.length}))
