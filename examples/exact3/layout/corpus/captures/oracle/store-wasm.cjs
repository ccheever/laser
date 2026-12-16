// A Wasm slice argument points at a pair of u32s for address and length.
// The production module uses its default stack. Allocate all caller data
// above the old end of memory, including the 64-bit return slot.
const fs = require('node:fs'), path=require('node:path'), assert=require('node:assert/strict')
const mod=new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api=new WebAssembly.Instance(mod).exports
const root=path.join(process.env.RUST_TREE,'layout/corpus')
const bytes=p=>fs.readFileSync(path.join(root,p))
const base=api.memory.grow(256)*65536
let heap=Buffer.from(api.memory.buffer)
const result=base
let at=base+8
function lend(n,unit=1){
  const buf=typeof n==='number'?null:n
  if(buf)n=buf.length
  const p=at
  at+=8
  heap.writeUInt32LE(at,p)
  heap.writeUInt32LE(n,p+4)
  if(buf)buf.copy(heap,at)
  at=Math.ceil((at+n*unit)/8)*8
  assert(at<=heap.length)
  return p
}
const ids=['','wrapping','inline','floats','scroll','margins','sizing','replaced','deep','columns','line-clamp','button-content','grid-style','length-math']
let checked=0, issued=0
for(const [id,dir] of ids.entries()){
  at=base+8
  const data=name=>bytes(path.join('data',dir,name))
  const dev=data('development.frames'),held=data('held-out.digests')
  const count=id?500:3000
  const inputs=[dev,held,bytes('src/browser-v2.mjs'),bytes('src/browser.mjs'),bytes('src/browser-columns.mjs'),bytes('data/classic-scrollbars.json')].map(b=>lend(b))
  const work=lend(dev.length+held.length+65536),index=lend(8*count,8),frames=lend(dev.length*2,4),msg=lend(dev.length+256)
  heap.fill(255,result,result+8)
  const status=api.laser_lc_captures_parse_both(id,...inputs,work,index,frames,msg,result)
  heap=Buffer.from(api.memory.buffer)
  assert.equal(status,0,dir)
  assert.equal(heap.readBigInt64LE(result),0n,dir)
  for(const [set,buf] of [dev,held].entries()){
    const lines=buf.toString().trimEnd().split('\n').slice(1)
    assert.equal(lines.length,count)
    for(const [i,line] of lines.entries()){
      const p=index+8+32*(count*set+i)
      const [seed,tag,first,size]=[0,8,16,24].map(offset=>Number(heap.readBigUInt64LE(p+offset)))
      const fields=line.split('\t')
      assert.equal(seed,Number(fields[0]))
      assert.equal(tag,set)
      if(set){
        assert.equal(size,32)
        assert.equal(held.subarray(first,first+size).toString(),fields[2])
      } else {
        assert(size>0)
        assert.equal(heap.readUInt32LE(frames+8+4*first),fields.length-2)
      }
      checked++
    }
  }
  // Exercise the command's separate 8 KiB HTML scratch on the default
  // production stack as well as the nested arrays used by parse_both.
  const [seed,key,...fields]=dev.toString().split('\n')[1].split('\t')
  const seeds=lend(1,8), keys=lend(32), counts=lend(1,4), request=lend(65536)
  heap.writeBigUInt64LE(BigInt(seed),seeds+8)
  const sent=api.laser_lc_captures_issue(id,seeds,...inputs.slice(2),keys,counts,work,request,result)
  heap=Buffer.from(api.memory.buffer)
  assert.equal(sent,0,dir)
  const length=Number(heap.readBigInt64LE(result))
  assert(length>0 && length<=65536)
  assert.equal(heap.subarray(keys+8,keys+40).toString(),key)
  assert.equal(heap.readUInt32LE(counts+8),fields.length)
  const doc=JSON.parse(heap.subarray(request+8,request+8+length).toString())
  assert.equal(doc.documents.length,1)
  issued+=doc.documents.length
  console.log(dir||'legacy',issued,checked)
}
assert.equal(checked,19000)
