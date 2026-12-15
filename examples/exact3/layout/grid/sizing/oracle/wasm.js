const fs = require('node:fs')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = w.memory.grow(1) * 65536
const view = new DataView(w.memory.buffer)
let count = 0
for (const line of fs.readFileSync('oracle/traces.tsv','utf8').trim().split('\n')) {
  const [id, steps, words] = line.split('\t')
  const data = words.slice(1,-1).split(',').map(BigInt)
  data.forEach((v,i) => view.setBigInt64(p+16+i*8,v,true))
  view.setUint32(p,p+16,true)
  view.setUint32(p+4,data.length*8,true)
  view.setUint32(p+8,0xffffffff,true)
  const status = w.laser_gd_sz_replay(p,Number(steps),p+8)
  const result = view.getUint32(p+8,true)
  if (status || result) throw Error(`axis ${id} status ${status} mismatch at ${result}`)
  count++
}
console.log(count)
