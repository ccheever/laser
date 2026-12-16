function selected(source,ranges,n=ranges.length/2) {
  at=base
  const code=text(source),pairs=slice(ranges,8),dst=slice({length:n},8)
  const count=call('paths',code,pairs,dst)
  if(count>=0xfffffffe)return count
  assert(count<=n)
  return Array.from({length:count},(_,j)=>span(code,word(dst,j)))
}
const cases=fs.readFileSync("oracle/paths.jsonl","utf8").trim().split("\n")
for(const row of cases){
  const [source,ranges,hits]=JSON.parse(row)
  assert.deepEqual(selected(source,ranges),hits)
  if(hits.length)assert.equal(selected(source,ranges,hits.length-1),0xfffffffe)
}
const max=0xffffffff
for(const bad of [[0,0],[2,0],[1,2],[1],[1,0,1,0],[1n<<32n|1n,0],[none,0]])
  assert.equal(selected('a',bad,1),max)
assert.equal(selected(Buffer.of(255),[]),max)
for(const q of ["'","\"","`"]){
  const hit=q+'release/x'
  for(const op of ["join(","resolve(","target","spawn","exec","Command","open","read","label",""]){
    const src='open\n'+op+hit+'\nread'
    assert.deepEqual(selected(src,[(op.length+5)*2**32+hit.length,0]),op==='label'||!op?[]:[hit])
  }
}
assert.deepEqual(selected('read.html',[9,0]),[])
assert.deepEqual(selected('.html',[5,0]),[])
assert.deepEqual(selected('!',[1,1]),['!'])
assert.deepEqual(selected('a b',[1,0,2*2**32+1,0]),['a','b'])
console.log("Tool path calls",cases.length)
