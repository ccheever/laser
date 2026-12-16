const fs = require("fs")
const moduleBytes = fs.readFileSync("define.wasm")
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
let p = e.__heap_base.value
e.memory.grow(1)
const dv = new DataView(e.memory.buffer)
const bytes = new Uint8Array(dv.buffer)
function slice(s) {
  const addr = p
  const data = Buffer.from(s)
  dv.setUint32(addr,addr+8,true)
  dv.setUint32(addr+4,data.length,true)
  bytes.set(data,addr+8)
  p += 8 + Math.ceil(data.length/8)*8
  return addr
}
const dst = slice(Buffer.alloc(128))
const empty = slice("")
const key = slice("K")
const value = slice("v")
if (e.laser_ts_define(empty,0,dst,p)!==0) throw Error("define trap")
const n = Number(dv.getBigInt64(p,true))
if (Buffer.from(bytes.slice(dst+8,dst+8+n)).toString() !== '--define:process.env.NODE_ENV="production"') throw Error("mode")
if (e.laser_ts_insert(empty,key,value,dst,p)!==0 || dv.getBigInt64(p,true)!==7n) throw Error("insert")
if (e.laser_ts_validate(empty,empty,p)!==0 || dv.getInt32(p,true)!==-1) throw Error("empty")
console.log(3)
