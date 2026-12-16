const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1)*65536
function check([kind,path,keys,text,x,y,yes]) {
  const name = Buffer.from(path), source = Buffer.from(kind ? y ?? '' : '')
  const need = keys.length*2 + 1
  const extra = ptr + 192 + name.length + source.length + text.length + keys.length*24 + need*8 - api.memory.buffer.byteLength
  if (extra>0) api.memory.grow(Math.ceil(extra/65536))
  const b = Buffer.from(api.memory.buffer)
  let cursor = ptr + 8
  function loan(data, size=1) {
    const p = cursor
    b.writeUInt32LE(p+8,p)
    b.writeUInt32LE(data.length,p+4)
    if (size === 8) data.forEach((v,i)=>b.writeBigUInt64LE(BigInt(v),p+8+8*i))
    else Buffer.from(data).copy(b,p+8)
    cursor += 8 + Math.ceil(size*data.length/8)*8
    return p
  }
  const query = loan(name), dirs = loan(keys,8), bytes = loan(text)
  if (kind) {
    assert.equal(api.laser_lo_units_reads_file(query,+x,+(y!==null),loan(source),dirs,bytes,ptr),0)
    assert.equal(b.readUInt8(ptr),+yes)
    return
  }
  const slots = cursor
  b.writeUInt32LE(slots+8,slots)
  b.fill(33,slots+8,slots+8+4*(need+4))
  for (const n of [need-1,need,need+3]) {
    b.writeUInt32LE(n,slots+4)
    assert.equal(api.laser_lo_units_dirs(dirs,bytes,slots,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(need))
    for (let i=n<need ? 0 : n;i<=need+3;i++) assert.equal(b.readUInt32LE(slots+8+4*i),0x21212121)
    if (n<need) continue
    const entries = Array.from({length:n},(_,i)=>b.readUInt32LE(slots+8+4*i))
    const last = new Map()
    keys.forEach((key,i)=>{
      const start = Math.floor(key/4294967296)
      last.set(Buffer.from(text.slice(start,start+(key>>>0))).toString(),i+1)
    })
    assert.deepEqual(entries.filter(Boolean).sort((a,b)=>a-b),Array.from(last.values()).sort((a,b)=>a-b))
    assert.equal(api.laser_lo_units_owner(query,bytes,dirs,slots,ptr),0)
    assert.equal(b.readUInt32LE(ptr),y)
    assert.equal(b.readUInt32LE(ptr+4),x)
  }
  // The published owner map (owner.lsrk over ../shared/unit_owner.lsrk),
  // when the build has it: each directory doubles as its package name.
  if (!api.laser_lo_units_owner_of) return
  cursor = slots + 8 + 4*(need+4)
  cursor += (8 - cursor % 8) % 8
  const pairs = loan(keys.flatMap(k=>[k,k]),8)
  const table = cursor
  b.writeUInt32LE(table+8,table)
  b.fill(33,table+8,table+8+4*(need+4))
  for (const n of [need-1,need,need+3]) {
    b.writeUInt32LE(n,table+4)
    assert.equal(api.laser_lo_units_owner_map(pairs,bytes,table,ptr),0)
    assert.equal(b.readBigUInt64LE(ptr),BigInt(need))
    for (let i=n<need ? 0 : n;i<=need+3;i++) assert.equal(b.readUInt32LE(table+8+4*i),0x21212121)
    if (n<need) continue
    assert.equal(api.laser_lo_units_owner_of(query,pairs,bytes,table,ptr),0)
    assert.equal(b.readUInt32LE(ptr),y)
    assert.equal(b.readUInt32LE(ptr+4),x)
    published++
  }
}
let published = 0
function replay() {
  check([0,"a/b",[1,4294967297,8589934593],[97,98,97],2,3])
  let count = 0
  for (const file of process.argv.slice(3)) {
    const lines = fs.readFileSync(file,'utf8').trim().split('\n')
    let keys, text
    // Apply the original time limit to bounded batches. Real catalogs
    // can supply tens of thousands of lookups in a single test.
    for (let at=0; at<lines.length; at+=256) {
      function batch() {
        for (const line of lines.slice(at,at+256)) {
          try {
            const row = JSON.parse(line)
            if (row[0]===0) {
              keys=row[2]
              text=row[3]
            }
            if (row[0]===2) {
              assert(keys && text && row.length===4)
              check([0,row[1],keys,text,row[2],row[3]])
            } else {
              assert(row[0]===0 || row[0]===1)
              check(row)
            }
          } catch(e) { console.error(line.slice(0,200)); throw e }
          count++
        }
      }
      require('node:vm').runInNewContext('batch()', {batch}, {timeout: 5000})
    }
  }
  assert(count > 0)
  assert(published > 0 || !api.laser_lo_units_owner_of)
  console.log(count)
}
replay()
