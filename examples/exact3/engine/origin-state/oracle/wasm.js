const fs = require('node:fs')
for (const file of process.argv.slice(2)) {
  const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file))).exports
  const p = wasm.memory.grow(1)*65536
  // Local arenas can grow memory and detach the preceding buffer.
  const words = () => new DataView(wasm.memory.buffer)
  if (wasm.laser_os_command) {
    // The exported slice descriptors are (data pointer, element count).
    const base = p+64
    const put = (at, v) => words().setUint32(at,v,true)
    const get = at => words().getUint32(at,true)
    const slot = i => base + i*4
    put(p,base)
    put(p+4,8192)
    const command = (op, a=0) => {
      if (wasm.laser_os_command(p,op,a,0,0,0,0,0n,p+8)) throw Error('command '+op)
      return get(p+8)
    }
    if (command(0) || command(46)!==138 || get(slot(95))!==138) throw Error('init cursor')
    put(p+16,p+24)
    put(p+20,2)
    put(p+24,0xa9c3)
    if (wasm.laser_os_string(p,p+16,p+8)) throw Error('os_string')
    const s = get(p+8)
    if (s!==140 || get(slot(s))!==2 || get(slot(s+1))!==138 || get(slot(139))!==169) throw Error('text')
    if (command(1,8192-144)!==144 || command(46)!==8192) throw Error('capacity')
    if (command(1,0)!==8192) throw Error('zero-sized allocation at end')
    if (!wasm.laser_os_command(p,1,1,0,0,0,0,0n,p+8)) throw Error('missing capacity refusal')
    // Use a separate region after the trap. An overlarge allocation
    // must fail before clearing any portion of the requested block.
    const short = slot(8192)
    put(p,short)
    put(p+4,512)
    command(0)
    command(56)
    put(p+20,1)
    put(p+24,command(1,220))
    if (wasm.laser_os_collect_region(p,p+16,p+8)) throw Error('reclaim')
    const live=get(p+8)
    if (get(p+24)!==0 || live<=138 || live>=358 || command(46)!==live) throw Error('retained garbage')
    command(1,511-live)
    put(short+511*4,12345)
    if (!wasm.laser_os_command(p,1,2,0,0,0,0,0n,p+8)) throw Error('partial allocation')
    if (get(short+511*4)!==12345 || get(short+95*4)!==511) throw Error('partial write')
  }
  let count = 0
  for (const [name,call] of Object.entries(wasm)) {
    if (!name.startsWith('laser_test_os_')) continue
    const flag = name.startsWith('laser_test_os_time_') || name === 'laser_test_os_wall'
    words().setUint32(p,0xffffffff,true)
    const status = call(p)
    const v = flag ? words().getUint8(p) : words().getUint32(p,true)
    if (status || v !== Number(flag)) throw Error(name+' status '+status+' result '+v)
    count++
  }
  if (!count) throw Error('missing exports')
  console.log(file, count, 'passed')
}
