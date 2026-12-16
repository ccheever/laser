import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

async function run(path) {
    const {instance:{exports:e}}=await WebAssembly.instantiate(readFileSync(path))
    const s=e.session_new(1,0n)
    assert.ok(s)
    assert.equal(e.session_new(1,0n),0)
    const result=[]
    const bytes=()=>Buffer.from(new Uint8Array(e.memory.buffer,e.output(s),e.output_len(s))).toString("hex")
    const call=(name,...args)=>{
        const code=e[name](s,...args)
        const diagnostic=Buffer.from(new Uint8Array(e.memory.buffer,e.message(s),e.message_len(s))).toString("hex")
        result.push([name,code,bytes(),e.next_tick(s).toString(),diagnostic,e.panicked(s),e.output_arena_len(s),e.output_staged(s)])
        return code
    }
    const input=buf=>new Uint8Array(e.memory.buffer,e.allocate(s,buf.length),buf.length).set(buf)
    input([7])
    assert.equal(call("make"),1)
    input([7,0,0,0,0,0,0,0])
    assert.equal(call("make"),0)
    input([255])
    assert.equal(call("input"),1)
    for (const kind of ["press","release"]) {
        input(readFileSync(kind))
        e.stamp(s,12)
        assert.equal(call("input"),0)
    }
    assert.equal(call("clock",3),0)
    assert.equal(call("bridge_holding"),0)
    const bridge=e.bridge_new(s,1)
    for (const [name,...args] of [["hash"],["state"],["bridge_take",bridge],["bridge_take",bridge],["advance",2n],["hash"],["state"],["save"]]){
        assert.equal(call(name,...args),0)
    }
    input(Buffer.from(bytes(),"hex"))
    assert.equal(call("load"),0)
    assert.equal(call("hash"),0)
    e.session_free(s)
    return result
}
const original=await run("reference.wasm")
const adapted=await run("browser.wasm")
assert.deepEqual(adapted,original)
console.log(original.length+" browser calls matched")
