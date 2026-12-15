// Compare actual exported row edits to a byte-for-byte independent model.
const fs = require("node:fs")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(1) * 65536
const mem = new Uint8Array(w.memory.buffer)
const dv = new DataView(w.memory.buffer)
const table = p+64, pool = p+128, key = p+192, result = p+32
const check = ok => { if (!ok) throw Error("laser_test_ibx_label_rows") }
let order = [], labels = ["","",""], used = 0
function put(slot,text,cap=64) {
  const data = Buffer.from(text)
  mem.set(data,key)
  const before = mem.slice(table,key)
  const next = used + data.length - Buffer.byteLength(labels[slot] || "")
  ;[table,3,pool,cap,key,data.length].forEach((n,i)=>dv.setUint32(p+i*4,n,true))
  dv.setBigUint64(result,999n,true)
  check(w.laser_ibx_set_label(p,p+8,used,slot,p+16,result)===0)
  const n = Number(dv.getBigUint64(result,true))
  if (slot>=3 || next>cap || used>cap) {
    check(n===0 && before.every((v,i)=>mem[table+i]===v))
    return
  }
  check(n===next+1)
  used=next
  labels[slot]=text
  order=order.filter(x=>x!==slot)
  if(text) order.push(slot)
  let offset=0
  const pairs=[0,0,0,0,0,0]
  for (const x of order) {
    pairs[x*2]=offset
    pairs[x*2+1]=Buffer.byteLength(labels[x])
    offset+=pairs[x*2+1]
  }
  check(pairs.every((v,i)=>dv.getUint32(table+4*i,true)===v))
  check(Buffer.from(mem.slice(pool,pool+used)).equals(Buffer.from(order.map(x=>labels[x]).join(""))))
}
put(3,"a")
put(2,"β")
put(0,"\0a")
put(1,"🐏")
put(0,"xyz",8)
put(0,"x",9)
put(2,"")
put(1,"")
put(2,"123")
put(2,"123")
put(0,"")
put(2,"")
