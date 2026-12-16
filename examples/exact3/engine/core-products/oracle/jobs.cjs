const bytes = require('fs').readFileSync('tests.wasm')
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = process.argv.slice(2)
if (!tests.length) throw Error('missing Wasm tests')
for (const name of tests) {
  const dst = 1024
  const result = new Uint8Array(api.memory.buffer)
  const old = result[dst]
  if (api['laser_' + name](dst) !== 0 || result[dst] !== 1) throw Error(name)
  result[dst] = old
}
console.log('replayed', tests.length)
// Wasm takes a pointer to each eight-byte slice descriptor. Keep
// the descriptors in a fresh page above the program's static data.
function checkCapacities(api) {
  const base = api.memory.grow(1) * 65536
  const caps = [4,736,27,32,128]
  const words = new Uint32Array(api.memory.buffer,base)
  const pointers = caps.map((size,i) => {
    words[2*i] = base + 1024*(i+1)
    words[2*i+1] = size
    return base+8*i
  })
  const job = () => api.laser_cp_job(137,...pointers,base+128)
  if (job() !== 0) throw Error('rejected full capacities')
  for (let i=0;i<caps.length;i++) {
    words[2*i+1]--
    const code=job()
    if (code !== 4) throw Error('expected precondition failure '+i+' got '+code)
    words[2*i+1]++
  }
}
checkCapacities(api)
