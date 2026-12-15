const fs = require('fs')
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('ps.wasm')))
const base = k.memory.grow(1) * 65536
const u = new Uint32Array(k.memory.buffer, base)
const bytes = fs.readFileSync(process.argv[2])
const data = new Uint32Array(bytes.buffer, bytes.byteOffset, bytes.length/4)
const nan = x => (x & 0x7fffffff) > 0x7f800000
let rows = 0
for (let i=0; i<data.length;) {
  const op=data[i++], n=data[i++], count=data[i++]
  u.set([base+64,n,base+256,12])
  u.set(data.subarray(i,i+n),16)
  i+=n
  const status=k.laser_ps_bounds(op,base,base+8,base+16)
  if (status || u[4]!==count) throw Error('status or count at row '+rows+' '+status+' '+u[4])
  for(let j=0;j<count;++j) if (u[64+j]!==data[i+j] && !(nan(u[64+j]) && nan(data[i+j]))) throw Error('wrong word '+j+' at row '+rows)
  i+=count
  rows++
}
console.log(rows)
