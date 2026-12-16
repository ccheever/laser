const fs = require('node:fs')
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(n => n.startsWith('laser_test_'))
if (tests.length !== Number(process.argv[3])) throw Error('unexpected wasm test count ' + tests.length)
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  let status
  try { status = api[name](slot) }
  catch (err) { throw Error(name + ' trapped: ' + err.message) }
  if (status !== 0 || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name)
}
console.log(tests.length, 'Wasm replays')

// Replay the Rust generator's sampled frames against every single-fault
// module. Wasm passes each Slice by reference to a pair (pointer, count).
if (process.argv[4]) {
  const path = require('node:path')
  const base = api.memory.grow(2) * 65536
  const dst = base + 65536
  const ret = base + 40
  function compare(name, args, expected) {
    const mem = Buffer.from(api.memory.buffer)
    let next = base + 48
    const slice = (index, address, len) => {
      mem.writeUInt32LE(address, base + index * 8)
      mem.writeUInt32LE(len, base + index * 8 + 4)
      return base + index * 8
    }
    const params = args.map(([data, size], index) => {
      const p = next
      next += (data.length + 7) & ~7
      if (next > dst || data.length % size) throw Error('bad sample')
      data.copy(mem, p)
      return slice(index, p, data.length / size)
    })
    if (expected.length > 65536) throw Error('oversize sample')
    mem.fill(255, dst, dst + expected.length)
    const status = api[name](...params, slice(params.length, dst, expected.length), ret)
    const result = Buffer.from(api.memory.buffer)
    if (status || result.readBigInt64LE(ret) !== BigInt(expected.length) ||
        !result.subarray(dst, dst+expected.length).equals(expected)) {
      throw Error('generated mismatch ' + name + ' ' + args[0][0].toString('hex').slice(0,150))
    }
  }
  const empty = [Buffer.alloc(0),1]
  for (const kind of ['ahap','manifest']) {
    const corpus = fs.readFileSync(path.join(process.argv[4], kind+'.corpus'))
    let p=0, count=0
    function blob() {
      const len = corpus.readUInt32LE(p)
      p += 4
      const value = corpus.subarray(p,p+len)
      if (value.length !== len) throw Error('short sample')
      p += len
      return value
    }
    while (p < corpus.length) {
      const input = [blob(),1]
      if (kind==='ahap') compare('laser_at_ahap_validate',[input],blob())
      else {
        const cells = [blob(),4], text = [blob(),1], expected = blob()
        compare('laser_at_haptics_for_manifest',[input,empty],expected)
        compare('laser_at_haptics_for_value',[cells,text,empty],expected)
      }
      ++count
    }
    if (!count) throw Error('empty corpus')
    console.log(kind, count, 'generated samples')
  }
}
