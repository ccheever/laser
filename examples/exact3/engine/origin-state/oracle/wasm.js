const fs = require('node:fs')
for (const file of process.argv.slice(2)) {
  const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
  const p = wasm.memory.grow(1)*65536
  const words = new DataView(wasm.memory.buffer)
  let count = 0
  for (const [name,call] of Object.entries(wasm)) {
    if (!name.startsWith('laser_test_os_')) continue
    const flag = name.startsWith('laser_test_os_time_') || name === 'laser_test_os_wall'
    words.setUint32(p,0xffffffff,true)
    const status = call(p)
    const v = flag ? words.getUint8(p) : words.getUint32(p,true)
    if (status || v !== Number(flag)) throw Error(name+' status '+status+' result '+v)
    count++
  }
  if (!count) throw Error('missing exports')
  console.log(file, count, 'passed')
}
