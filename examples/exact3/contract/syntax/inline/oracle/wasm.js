const fs = require('node:fs')
const assert = require('node:assert/strict')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2] || 'lib.wasm'))).exports
const base = api.memory.grow(1) * 65536
const mem = Buffer.from(api.memory.buffer)
let pos, desc, n = 0
function loan(bytes) {
  mem.writeUInt32LE(pos, desc)
  mem.writeUInt32LE(bytes.length, desc + 4)
  bytes.copy(mem, pos)
  pos += bytes.length
  desc += 8
  return desc - 8
}
for (const line of fs.readFileSync('names.txt', 'utf8').trimEnd().split('\n')) {
  const [s, arg, expected] = line.split(' ')
  desc = base
  pos = base + 64
  const name = loan(Buffer.from(s, 'hex'))
  const lifted = arg.startsWith('+')
  const args = lifted ? [name, Number(arg)] : [loan(Buffer.from(arg, 'hex')), name]
  const dst = loan(Buffer.alloc(expected.length / 2))
  const result = base + 32
  const call = lifted ? api.laser_cs_lifted : api.laser_cs_hoisted
  assert.equal(call(...args, dst, result), 0)
  assert.equal(mem.readUInt32LE(result), expected.length / 2)
  assert.equal(mem.subarray(mem.readUInt32LE(dst), pos).toString('hex'), expected)
  n++
}
console.log(n)
const queries=fs.readFileSync('queries.bin')
let checks=0
for(let p=0;p<queries.length;checks++){
  const length=queries.readUInt32LE(p), size=queries.readUInt32LE(p+4)
  const b=queries.subarray(p+8,p+8+length)
  p+=length+8
  const data=base+128
  const required=data+size*8
  if(required>api.memory.buffer.byteLength)api.memory.grow(Math.ceil((required-api.memory.buffer.byteLength)/65536))
  const m=Buffer.from(api.memory.buffer)
  const n=b.readUInt32LE(16)
  m.writeUInt32LE(data,base)
  m.writeUInt32LE(size,base+4)
  b.copy(m,data,20,20+n*8)
  assert.equal(api.laser_cs_in_query(...[0,4,8,12].map(i=>b.readUInt32LE(i)),base,base+16),0)
  const root=m.readUInt32LE(base+16),stack=[]
  assert.notEqual(root,0xffffffff)
  const word=i=>m.readBigUInt64LE(data+8*i)
  for(let q=20+n*8;q<b.length;q+=16){
    const code=b.readUInt32LE(q),depth=code&65535,i=b.readUInt32LE(q+4)
    const value=depth?word(Number(word(stack[depth-1]+4))+i):BigInt(root)
    if(code<65536)assert.equal(value,b.readBigUInt64LE(q+8))
    else {
      const id=Number(value)
      stack[depth]=id
      assert.equal(Number(word(id)+word(id+1)*256n),b.readUInt32LE(q+8))
      assert.equal(Number(word(id+2)),b.readUInt32LE(q+12))
    }
  }
}
console.log(checks)
