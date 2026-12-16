// Mirror the native registry probes through the portable slice ABI.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const mod = new WebAssembly.Module(fs.readFileSync("joined.wasm"))
const api = new WebAssembly.Instance(mod).exports
const base = api.memory.grow(1) * 65536
const view = () => new DataView(api.memory.buffer)
const bytes = (start, length) => Buffer.from(api.memory.buffer, start, length)
let count = 0
for (const line of fs.readFileSync("wire.tsv","utf8").trimEnd().split("\n")) {
  const [input, scratch, capacity, packed, frame, all, has, router] = line.split("\t")
  const data = Buffer.from(input,"hex"), expected = Buffer.from(frame,"hex")
  const every = Number(all), lists = Number(has)
  let next = base + 8
  function loan(size, width) {
    const p=next
    next+=8+Math.ceil(size*width/8)*8
    assert.ok(next<=base+65536)
    view().setUint32(p,p+8,true)
    view().setUint32(p+4,size,true)
    bytes(p+8,size*width).fill(0)
    return p
  }
  const src=loan(data.length,1), work=loan(+scratch,4), dest=loan(+capacity,8)
  const spans=loan(+packed,1), out=loan(expected.length,1)
  data.copy(bytes(src+8,data.length))
  function call(fn,...args) {
    assert.equal(fn(...args,base),0)
    return view().getUint32(base,true)
  }
  const word = i => view().getBigUint64(dest+8+8*i,true)
  const registry = () => call(api.laser_at_prebuilt_registry,every,lists,src,work,spans,out,dest)
  if (every) {
    view().setUint32(dest+4,1,true)
    assert.notEqual(registry(),0)
    view().setUint32(dest+4,2,true)
    view().setUint32(out+4,expected.length-1,true)
    assert.equal(registry(),0xfffffffe)
    assert.equal(word(0),BigInt(expected.length))
    assert.deepEqual(bytes(out+8,expected.length),Buffer.alloc(expected.length))
    view().setUint32(out+4,expected.length,true)
    view().setUint32(dest+4,Number(capacity),true)
  } else {
    for (let draws=0;draws<=1;draws++) {
      const status=call(api.laser_at_prebuilt_for_plan,src,draws,work,dest)
      if (!expected.length) {
        const other=loan(+capacity,8)
        assert.notEqual(status,0)
        assert.equal(call(api.laser_at_selection_wire_sources,src,work,other),status)
        assert.deepEqual(bytes(dest+8,capacity*8),bytes(other+8,capacity*8))
      } else {
        assert.equal(status,0)
        assert.equal(word(0),BigInt(2*draws+lists))
        assert.equal(word(1),0xffffffffn)
      }
      count++
    }
  }
  const status=registry()
  if (!expected.length) assert.notEqual(status,0)
  else {
    assert.equal(status,0)
    assert.equal(word(0),BigInt(expected.length))
    assert.equal(word(1),BigInt(router))
    assert.deepEqual(bytes(out+8,expected.length),expected)
  }
  count++
}
console.log(count)
