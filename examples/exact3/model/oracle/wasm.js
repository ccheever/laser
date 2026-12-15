const fs = require('node:fs')
const assert = require('node:assert/strict')
const path = process.env.S
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2] || path+'/model.wasm'))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const { laser_model_delivered:delivered, memory, laser_model_session:call, laser_model_run:run, __heap_base:heap } = new WebAssembly.Instance(mod).exports
memory.grow(96)
const bytes = Buffer.from(memory.buffer)
const h = (heap.value+7)&~7
const m = h+32, input = m+2097152, dst = input+262144
function slice(p, ptr, n) {
  bytes.writeUInt32LE(ptr,p)
  bytes.writeUInt32LE(n,p+4)
}
let count = 0, sessions = 0, steps = 0
const view=dst+262144, active=view+8
slice(view,active,262144)
function transaction(mode,app,press,ns,text,gen=0n,owner=0n,kind=0) {
  slice(h+8,input,bytes.write(text,input))
  if(call(view,h,h+8,h+16,mode,app,press,ns,gen,owner,kind,h+24)!==0)
    throw Error('session trap '+count)
  assert.equal(bytes.readUInt32LE(h+28),0,'session status '+count)
  return bytes.subarray(dst,dst+bytes.readUInt32LE(h+24)).toString()
}
for(const [mode,press,session,code,text,answer] of JSON.parse(fs.readFileSync(path+'/vectors.json'))) {
  slice(h,m,262144)
  slice(h+8,input,bytes.write(text,input))
  slice(h+16,dst,262144)
  if(run(h,h+8,h+16,mode,BigInt(session),press,h+24)!==0)
    throw Error('batch trap '+count)
  assert.equal(bytes.readUInt32LE(h+28),code,'status '+count)
  assert.equal(bytes.subarray(dst,dst+bytes.readUInt32LE(h+24)).toString(),answer,'case '+count)
  if(mode===7 && code===0) {
    const [header,...commands]=text.trimEnd().split('\n')
    const app=Number(header.split(' ')[2])
    transaction(1,app,press,BigInt(session),'')
    let response=''
    for(const cmd of commands) {
      response+=transaction(2,0,0,0n,cmd)
      steps++
    }
    response+='---\n'+transaction(0,0,0,0n,'')
    assert.equal(response,answer,'incremental '+count)
    transaction(13,0,0,0n,'')
    sessions++
  }
  count++
}
console.log('wasm matched '+count+' vectors')
if(sessions) {
  for(let v=0;v<22;v++) {
    assert.equal(delivered(v,h+24),0)
    assert.equal(bytes[h+24],Number([0,15,21].includes(v)))
  }
  // Same namespace and ticket, different owner and kind. Compare the
  // verdict to the independent Rust carrier run and check no state write.
  const carrier=fs.readFileSync(path+'/reference-cap.log','utf8').split('\n')
  const expected=carrier[0].split(' ')[4]
  transaction(1,6,0,100n,'')
  const setup=JSON.parse(fs.readFileSync(path+'/vectors.json')).find(
    ([mode,,ns,,text])=>mode===7 && ns==='100' && text.startsWith('exact-schedule 2 6 7\ncreate 0 Visit 1\ncreate 1 Component 2\ncreate 2 Argument 3\ncall post 3 0\ndrain\n'))
  for(const c of setup[4].split('\n').slice(1,6))transaction(2,0,0,0n,c)
  const before=transaction(11,0,0,0n,'')
  const after=transaction(3,0,0,100n,'deliver 1 0 value 5',0n,3n,0)
  const row=transaction(0,0,0,0n,'').trimEnd().split('\n').at(-1)
  assert.equal(row.split('\t')[4],expected)
  assert.equal(before,after)
  transaction(13,0,0,0n,'')
  for(const line of carrier.slice(8,11)) {
    const [verdict,command]=line.split(' Observation ')[0].split(/ (.*)/)
    transaction(1,0,0,100n,'')
    for(const c of setup[4].split('\n').slice(1,4))transaction(2,0,0,0n,c)
    transaction(2,0,0,0n,command)
    const old=transaction(11,0,0,0n,'')
    assert.equal(transaction(3,0,0,100n,'deliver 1 0 value 5',0n,3n,0),old)
    const record=transaction(0,0,0,0n,'').trimEnd().split('\n').at(-1)
    assert.equal(record.split('\t')[4],verdict)
    transaction(13,0,0,0n,'')
  }
  console.log('incremental matched '+sessions+' sessions '+steps+' steps and cross-model delivery')
}
