from pathlib import Path
def lit(s):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(s))+'"'
for j,line in enumerate(Path("names.txt").read_text().splitlines()):
    name,arg,answer=line.split(' ')
    func=f'cs_lifted(name: {lit(name)}, n: {arg[1:]}' if arg.startswith('+') else f'cs_hoisted(component: {lit(arg)}, name: {lit(name)}'
    n=len(answer)//2
    print(f'''pub fn test_cs_inline_name_{j}() -> bool:
  var dst: FixedArray[u8, {n+1}]=fixed_new()
  if {func}, edit dst: dst.as_mut_slice().take_mut({n-1}))!=CS_NONE: return false
  for i in 0..<{n+1}:
    if dst[i]!=0: return false
  if {func}, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false
  if {func}, edit dst: dst.as_mut_slice())!={n}: return false
  return dst.as_slice().eq_at(0,{lit(answer)}) and dst[{n}]==0''')
import json,struct,hashlib
layout=json.loads(Path('layout.json').read_text())
def load():
    for l in Path('answers').read_text().splitlines():
        op,x,y,z,target,size,rest=l.split(' ',6)
        a,b=rest.split('] [')
        yield [*map(int,(op,x,y,z,target,size)),json.loads(a+']'),json.loads('['+b)]
def trace(doc,root,scalar,op):
    # A step either descends into a row and checks its shape or tests
    # one primitive field. The caller never compares allocation addresses.
    def visit(depth,index,id,primitive):
        if primitive or not id:
            yield struct.pack('<IIQ',depth,index,id)
            return
        k,t,n,cap,start=doc[id:id+5]
        if op==27 and k==1:t=3
        yield struct.pack('<IIII',depth+65536,index,k+t*256,n)
        if k in (1,7,2,180,199):refs=[k==1 and op!=27]*n
        else:refs=layout[f'{k}.{t}']
        assert len(refs)==n
        for j,ref in enumerate(refs):
            yield from visit(depth+1,j,doc[start+j],not ref)
    return b''.join(visit(0,0,root,scalar))
cases=list(load())
size=max(256,max(t[5] for t in cases)*2)
print('''fn cs_in_u64(b: Slice[u8], i: u32) -> u64:
  return as_u64(b.read_u32_le(i)) | (as_u64(b.read_u32_le(i+4))<<32)

fn cs_in_replay(b: Slice[u8]) -> bool:
  let n=b.read_u32_le(16)
  var a: FixedArray[u64, SIZE]=fixed_new()
  for j in 0..<n: a[j]=cs_in_u64(b:, i: 20+j*8)
  let answer=cs_in_query(op: b.read_u32_le(0), x: b.read_u32_le(4), y: b.read_u32_le(8), z: b.read_u32_le(12), edit a: a.as_mut_slice())
  if answer==CS_NONE: return false
  var stack: FixedArray[u32, 512]=fixed_new()
  let start=20+n*8
  let count=(b.len-start)/16
  for j in 0..<count:
    let pos=start+j*16
    let code=b.read_u32_le(pos)
    let depth=code&65535
    var actual=as_u64(answer)
    if depth!=0:
      let parent=stack[depth-1]
      actual=a[as_u32(a[parent+4])+b.read_u32_le(pos+4)]
    if code<65536:
      if actual!=cs_in_u64(b:, i: pos+8): return false
    else:
      let x=as_u32(actual)
      if x==0 or as_u32(a[x])+as_u32(a[x+1])*256!=b.read_u32_le(pos+8): return false
      if as_u32(a[x+2])!=b.read_u32_le(pos+12): return false
      stack[depth]=x
  return true'''.replace('SIZE',str(size)))
with open('queries.bin','wb') as f, open('hashes.txt','w') as hashes:
    for j,(op,x,y,z,target,used,input,answer) in enumerate(cases):
        b=struct.pack('<5I',op,x,y,z,len(input))+struct.pack('<%dQ'%len(input),*input)
        b+=trace(answer,target,op in {1,2,4,5,7,8,10,11,12,13,34,39,41,42,53},op)
        f.write(struct.pack('<II',len(b),size)+b)
        print(op,hashlib.sha256(b).hexdigest(),file=hashes)
        print(f'pub fn test_cs_in_query_{op}_{j}() -> bool:\n  return cs_in_replay({lit(b.hex())})')
