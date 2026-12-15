// The game and K library have separate memories. Marshal the generated
// slice descriptors and GcContentRead by value across their Wasm boundary.
import assert from "node:assert/strict"
import {readFileSync,writeFileSync} from "node:fs"
async function instantiate(file,env={}) {
    return (await WebAssembly.instantiate(readFileSync(file+".wasm"),{env})).instance.exports
}
const expected=(await instantiate("game_stock")).presentation()
assert.equal(expected,0x111111)
const k=await instantiate("content")
const result=k.__heap_base.value
k.memory.grow(1)
const buf=Buffer.from(k.memory.buffer)
const modes=[]
const calls=[]
const readSize=48
let game
function bridge(name,fn) {
    return (...args)=>{
        const src=Buffer.from(game.memory.buffer)
        let at=result+readSize
        function copy(ptr,size){
            const pos=at
            at+=Math.ceil(size/8)*8
            assert(at<=buf.length && ptr+size<=src.length)
            src.copy(buf,pos,ptr,ptr+size)
            return pos
        }
        function span(ptr,width=1) {
            const desc=copy(ptr,8)
            const data=copy(src.readUInt32LE(ptr),width*src.readUInt32LE(ptr+4))
            buf.writeUInt32LE(data,desc)
            return desc
        }
        const dest=args.pop()
        const size=fn(span,copy,...args)
        assert.equal(buf.copy(src,dest,result,result+size),size)
        calls.push(name)
        return 0
    }
}
game=await instantiate("game_adapted",{
    laser_gc_content_provider:bridge("provider",(_,__,...args)=>{
        assert.deepEqual(args,[1,0,0,1])
        assert.equal(k.laser_gc_content_provider(...args,result),0)
        assert.equal(buf.readUInt32LE(result),2)
        return 4
    }),
    laser_gc_content_scope:bridge("scope",(span,_,rows,name,key,keys,mode,delivery)=>{
        assert.equal(delivery,1)
        assert.equal(k.laser_gc_content_scope(span(rows,8),span(name),span(key),span(keys),mode,delivery,result),0)
        assert.equal(buf.readUInt32LE(result+16),0)
        assert.equal(buf.readUInt32LE(result+20),0)
        assert.equal(buf.readUInt32LE(result+36),4)
        modes.push(mode)
        return readSize
    }),
    laser_gc_content_read_request:bridge("request",(span,copy,provider,read,bytes)=>{
        assert.equal(k.laser_gc_content_read_request(provider,copy(read,readSize),span(bytes),result),0)
        assert.equal(buf.readUInt32LE(result),1)
        return 4
    }),
    laser_gc_content_read_complete:bridge("complete",(_,__,code,decoded)=>{
        assert.equal(k.laser_gc_content_read_complete(code,decoded,result),0)
        assert.equal(buf.readUInt32LE(result),0)
        return 4
    })
})
assert.equal(game.presentation(),expected)
assert.deepEqual(modes.sort(),[0,1,2])
assert.deepEqual(calls,Array(3).fill(["provider","scope","request","complete"]).flat())
writeFileSync("game.count",String(modes.length))
console.log("Release Wasm game matched all three presentation scopes")
