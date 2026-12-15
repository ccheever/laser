"""Repack the stock postorder programs as typed document loans."""
from pathlib import Path
import struct,sys,hashlib
pack=struct.pack
def take(f,n):
    b=f.read(n)
    assert len(b)==n
    return b
def doc(f):
    n,m,l,h=struct.unpack('<4I',take(f,16))
    ops=take(f,4*n)
    words=take(f,8*m)
    edges=take(f,4*l)
    buf=take(f,h)
    rows=bytearray()
    ranges=bytearray()
    ends=[0,0,0]
    for k,t,size in struct.iter_unpack('<3I',ops):
        p=min(k,2)
        start=ends[p]
        ends[p]+=size
        if p==2:rows.extend(pack('<4I',k,t,start,ends[p]))
        else:ranges.extend(pack('<2I',start,ends[p]))
    assert ends==[h,l,m]
    return [rows,words,ranges,edges,buf]
def load():
    with open('answers.bin','rb') as f:
        while header:=f.read(12):
            i,root,err=struct.unpack('<3I',header)
            before,after=doc(f),doc(f)
            dims=[len(v)//w for v,w in zip(before+after,[4,8,4,4,1]*2)]
            yield i,dims,pack('<12I',root,err,*dims)+b''.join(before+after)
def literal(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'
def replay(path,selected):
    sizes=[max(d[j] for i,d,b in selected) for j in range(10)]
    work=min(900000,max(4096,4*sum(sizes)))
    fields=['rows','cells','ranges','edges','buf','dst','payload','spans','items','bytes']
    widths=[4,8,4,4,1]*2
    with path.open('w') as f:
        def line(s):print(s,file=f)
        line('fn cs_norm_replay(b: Slice[u8]) -> bool:')
        line('  var offset: u32=48')
        for i,(name,w,n) in enumerate(zip(fields,widths,sizes)):
            line(f'  let n{i}=b.read_u32_le({8+i*4})')
            line(f'  var {name}: FixedArray[u{w*8}, {max(1,n)}]=fixed_new()')
            if i==5:
                line(f'  var kinds: FixedArray[u8, {sizes[7]//2}]=fixed_new()')
                line('  var lengths: FixedArray[u32, 8]=fixed_new()')
                line(f'  var work: FixedArray[u64, {work}]=fixed_new()')
            if i<5:
                line(f'  for i in 0..<n{i}:')
                rhs={1:'b[offset]',4:'b.read_u32_le(offset)',8:'as_u64(b.read_u32_le(offset)) | (as_u64(b.read_u32_le(offset+4))<<32)'}[w]
                line(f'    {name}[i]={rhs}')
                line(f'    offset+={w}')
        args=', '.join(f'{name}: {name}.as_slice().take(n{i})' for i,name in enumerate(fields[:5]))
        dst=', '.join(f'edit {name}: {name}.as_mut_slice().take_mut(n{i})' for i,name in enumerate(fields[5:],5))
        dst=dst.replace('edit items:','edit kinds: kinds.as_mut_slice(), edit items:')
        line(f'  let status=cs_normalize_merged(root: n0/4-1, {args}, edit a: work.as_mut_slice(), {dst}, edit lengths: lengths.as_mut_slice())')
        line('  if status>1 or (status==1)!=(b.read_u32_le(4)!=CS_NONE): return false')
        line('  if lengths[5]!=b.read_u32_le(0) or lengths[6]!=b.read_u32_le(4): return false')
        line('  if offset==b.len: offset=48')
        for i in range(5,10):
            w=widths[i]
            line(f'  if lengths[{i-5}]!={["n5/4","n6","n7/2","n8","n9"][i-5]}: return false')
            line(f'  for j in 0..<n{i}:')
            rhs={1:'b[offset]',4:'b.read_u32_le(offset)',8:'(as_u64(b.read_u32_le(offset)) | (as_u64(b.read_u32_le(offset+4))<<32))'}[w]
            line(f'    if {fields[i]}[j]!={rhs}: return false')
            line(f'    offset+={w}')
        line('  return offset==b.len')
        for i,d,b in selected:
            line(f'pub fn test_cs_norm_case_{i}() -> bool:')
            line(f'  return cs_norm_replay({literal(b)})')

def prepare():
    hashes=[]
    vectors=[]
    with open('loans.bin','wb') as loans:
        for i,d,b in load():
            hashes.append(hashlib.sha256(b).hexdigest())
            loans.write(pack('<I',len(b))+b)
            mid=(len(b)+48)//2
            if d[:5]==d[5:] and b[48:mid]==b[mid:]:b=b[:mid]
            vectors.append((i,d,b))
    Path('hashes.txt').write_text('\n'.join(hashes)+'\n')
    print(len(vectors),'document comparisons')
    count=int(Path("extra.count").read_text())
    replay(Path("extras.lsrk"),vectors[-count:])
    vectors=vectors[:-count]
    group=[]
    size=0
    batch=0
    for v in sorted(vectors,key=lambda x:len(x[2]),reverse=True):
        group.append(v)
        size+=len(v[2])
        if size>=3000000 or len(group)>=400:
            replay(Path(f'cases{batch:03}.lsrk'),group)
            batch+=1
            size=0
            group=[]
    if group:replay(Path(f'cases{batch:03}.lsrk'),group)

if __name__=='__main__':prepare()
