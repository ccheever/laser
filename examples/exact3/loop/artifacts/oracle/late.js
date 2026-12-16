at=base
const program={reason:'compiler-artifact',target:{name:'leaf',kind:['test'],src_path:'/w/src.rs'},manifest_path:'/w/Cargo.toml',package_id:'leaf',executable:'/tmp/leaf',profile:{test:true}}
const first=JSON.stringify(program)
delete program.manifest_path
const both=first+'\n'+JSON.stringify(program)
const doc=text('{"packages":[{"id":"leaf","version":"1.0.0","authors":[]}]}')
const meta=slice(Buffer.alloc(256)),data=slice(Buffer.alloc(1024))
const size=slice({length:3},4)
function probe(log,n) {
  return call('products',doc,text(log),0,0,meta,data,slice(Buffer.alloc(n)),size)
}
assert.equal(probe(first,1024),0)
const used=bytes().readUInt32LE(ptr(size)+8)
// The last frame holds "{}". Leave just three bytes for the four-byte
// terminator before it. Exhaustion must precede the second JSON error.
assert.equal(probe(both,used-7),0xffffffff)
assert.equal(probe(both,used-6),1)
