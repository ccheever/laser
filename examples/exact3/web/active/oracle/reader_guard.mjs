import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const [rust,path,...entries]=process.argv.slice(2)
const load=p=>new WebAssembly.Instance(new WebAssembly.Module(readFileSync(p))).exports
const input=Buffer.from('**résumé**')
function run(reader) {
    const p=reader.prepare(input.length)
    assert(p)
    new Uint8Array(reader.memory.buffer,p,input.length).set(input)
    const a=reader.parse(), n=reader.size()
    assert(a && n)
    return Buffer.from(new Uint8Array(reader.memory.buffer,a,n))
}
const expected=run(load(rust))
const all=(1<<entries.length)-1
const refused=[]
for (let i=-1;i<entries.length;i++) {
    const reader=load(path)
    const bypass=i<0 ? 0 : 1<<i
    const ptr=reader.inject(bypass,expected.length)
    new Uint8Array(reader.memory.buffer,ptr,expected.length).set(expected)
    assert.deepEqual(run(reader),expected)
    assert.equal(reader.trace(),all^bypass)
    if (reader.trace()!==all) refused.push(entries[i])
}
assert.deepEqual(refused,entries)
console.log(JSON.stringify({entries:entries.length,refused:refused.length,substitutions:refused}))
