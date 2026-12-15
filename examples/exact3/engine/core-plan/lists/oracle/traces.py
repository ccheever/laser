from pathlib import Path
import struct,zlib
from replay import literal
def traces(directory):
    return sorted(set(p.read_bytes() for p in directory.iterdir()),key=lambda x:(len(x),x))

def pack(cases):
    return zlib.compress(b''.join(struct.pack('<I',len(b))+b for b in cases),9)

def unpack():
    a=zlib.decompress(Path('oracle/plans.z').read_bytes())
    at=0
    cases=[]
    while at<len(a):
        n=struct.unpack_from('<I',a,at)[0]
        at+=4
        cases.append(a[at:at+n])
        at+=n
    assert at==len(a)
    return cases

def calls(case):
    n,t=struct.unpack_from('<II',case)
    at=8+4*n
    while at<len(case)-t:
        op,i,arg,k=struct.unpack_from('<IIII',case,at)
        at+=16
        yield op,i,arg,struct.unpack_from('<'+'I'*k,case,at)
        at+=4*k
    assert at==len(case)-t

def selected(cases):
    seen=set()
    for c in cases:
        features=set()
        for op,i,arg,reply in calls(c):
            if op==9:
                features.update((op,x) for x in reply[1::3])
            else:features.add((op,arg,reply[0]))
        if features-seen:
            yield c
            seen.update(features)

def replay(cases):
    code=[Path('oracle/traces.lsrk').read_text()]
    for i,c in enumerate(cases):
        n,t=struct.unpack_from('<II',c)
        # Full plan-sized buffers for the largest corpus entries only.
        code.extend(['@export_abi',f'pub fn test_cp_lists_trace_{i}() -> u32:',
                     f'\tvar d:FixedArray[u32,{n}]=fixed_new()',
                     f'\tvar dst:FixedArray[u32,{n+128}]=fixed_new()',
                     f'\treturn cp_lists_trace(data:{literal(c)},edit d:d.as_mut_slice(),edit dst:dst.as_mut_slice())'])
    return '\n'.join(code)+'\n'

if __name__=='__main__':
    from source import source
    import os
    tmp=Path(os.environ['TMPDIR'])
    data=traces(tmp/'traces')
    Path('oracle/plans.z').write_bytes(pack(data))
    subset=list(selected(data))
    print(len(subset),sum(map(len,subset)))
    (tmp/'sample.lsrk').write_text(source()+replay(subset))
