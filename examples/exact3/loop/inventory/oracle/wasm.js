const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(mod).length, 0)
const port = new WebAssembly.Instance(mod).exports
const base = port.memory.grow(4) * 65536
const bytes = Buffer.from(port.memory.buffer)
let offset
function slice(data, size = 1) {
  const descriptor = offset
  const p = offset + 8
  const n = data.length * size
  offset = p + Math.ceil(n/8)*8
  assert(offset <= bytes.length)
  bytes.writeUInt32LE(p, descriptor)
  bytes.writeUInt32LE(data.length, descriptor+4)
  bytes.fill(0,p,p+n)
  if (Buffer.isBuffer(data)) data.copy(bytes,p)
  else data.forEach((v,i)=>bytes.writeBigUInt64LE(v,p+8*i))
  return descriptor
}
const text = s => slice(Buffer.from(s))
const loan = (n,size=1) => slice({length:n,forEach(){}},size)
const read = (d,n) => bytes.toString('utf8',bytes.readUInt32LE(d),bytes.readUInt32LE(d)+n)
function call(name, size, ...args) {
  const result = offset
  offset += 8
  const code = port['laser_lo_inventory_'+name](...args,result)
  assert.equal(code,0,name)
  if (size===8) return Number(bytes.readBigInt64LE(result))
  return bytes.readUIntLE(result,size)
}
let count = 0
for (const [kind,a,b,c,d,e] of JSON.parse(fs.readFileSync(process.argv[3]))) {
  offset = base
  if (kind==='path') {
    assert.equal(call('under',1,text(a),text(b)),Number(c))
    assert.equal(call('validate',1,text(a)),Number(d))
    assert.equal(call('input',1,text(a)),Number(e))
  } else if (kind==='lock') {
    const keys=loan(1024),rows=loan(1024,4)
    const n=call('graph',8,text(a),loan(8192,4),loan(1024),keys,rows)
    if (c===null) assert.equal(n,-1)
    else {
      assert(n>=0)
      const dst=loan(4096)
      const size=call('project',8,n,rows,keys,text(b),slice([BigInt(Buffer.byteLength(b))],8),loan(n),dst)
      assert.equal(read(dst,size),c)
    }
  } else if (kind==='digest') {
    let len=0
    const parts=a.map(s=>{
      const size=Buffer.byteLength(s)
      const span=(BigInt(len)<<32n)|BigInt(size)
      len+=size
      return span
    })
    const dst=loan(64)
    assert.equal(call('digest',4,text(a.join('')),slice(parts,8),loan(len+parts.length*8),dst),64)
    assert.equal(read(dst,64),b)
  } else continue
  count++
}
console.log(count)
