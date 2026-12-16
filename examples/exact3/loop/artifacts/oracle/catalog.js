function ids(items){
  const d=slice({length:items.length},4)
  items.forEach((v,i)=>bytes().writeUInt32LE(v,ptr(d)+i*4))
  return d
}
const values=(d,n)=>Array.from({length:n},(_,i)=>bytes().readUInt32LE(ptr(d)+4*i))
function assign(paths,roots,table) {
  const flag=alloc(8)
  assert.equal(api.laser_lo_artifacts_assign(text(paths),slice(roots,8),table,flag),0)
  return bytes()[flag]
}
const records=fs.readFileSync("oracle/catalog.jsonl","utf8").trim().split("\n")
for(const row of records){
  at=base
  const [src,words,expected,paths,roots,units]=JSON.parse(row)
  const catalog=slice(words,8),input=text(src),data=slice(Buffer.alloc(1024)),scratch=slice({length:512},8)
  const dst=slice(Buffer.alloc(1024)),names=slice({length:6},8),table=ids(Array(9).fill(0))
  const candidates=(w=catalog,a=data,b=scratch,out=dst,keys=names,rows=table)=>call('candidates',input,w,a,b,out,keys,rows)
  const n=candidates()
  assert.equal(n,expected.length)
  assert.deepEqual(expected.map((_,i)=>span(dst,word(names,i))),expected)
  assert.equal(assign(paths,roots,table),1)
  const v=values(table,9),root=text(paths)
  const get=id=>id===0xffffffff?null:span(root,BigInt(roots[id]))
  assert.deepEqual(units.map((_,i)=>[get(v[3*i]),get(v[3*i+1]),!!(v[3*i+2]&1)]),units)
  assert.equal(candidates(catalog,data,scratch,dst,names,ids(Array(8).fill(0))),0xffffffff)
  if(n){
    assert.equal(candidates(catalog,data,scratch,dst,slice({length:n-1},8)),0xffffffff)
    assert.equal(candidates(catalog,data,scratch,text('')),0xffffffff)
    assert.equal(candidates(catalog,data,slice([],8)),0xffffffff)
  }
  assert.equal(candidates(slice(words.slice(0,-1),8)),0xfffffffe)
  assert.equal(candidates(slice([0],8)),0xfffffffe)
}
at=base
for(const [projects,row] of [[[none,0],[0,1]],[[none,0],[2,0,0]],[[none,0],[0,2,0]],[[none,0],[1,0,16]],[[none,0,1],[0,0,0]],[[1,0],[]],[[none,1],[]],[[none],[]]]){
  const d=ids(row)
  assert.equal(assign('',projects,d),0)
  assert.deepEqual(values(d,row.length),row)
}
function growth(op,phase,group,capacity){
  const w=Array(20).fill(0)
  w[0]=op;w[9]=7;w[10]=12;w[11]=phase;w[19]=group
  const table=slice(w,8),flag=alloc(8)
  assert.equal(api.laser_lo_artifacts_extend(table,capacity,flag),0)
  if(bytes()[flag]){
    assert.equal(word(table,10),BigInt(capacity-7))
    assert.equal(word(table,14),BigInt(capacity-7))
  }else assert.equal(word(table,10),12n)
  return bytes()[flag]
}
for(const op of [6,12]){
  for(const n of [19,20,0xffffffff])assert.equal(growth(op,4,3,n),1)
  for(const n of [0,6,7,18])assert.equal(growth(op,4,3,n),0)
  assert.equal(growth(op,3,3,100),0)
  assert.equal(growth(op,4,4,100),0)
}
assert.equal(growth(0,4,3,100),0)
console.log('Catalog vectors',records.length)
