"""Frame the generated binary evidence for zero-argument Pilot entry points."""
from pathlib import Path
import os,struct,collections
s=Path(os.environ['S'])
def split():
    b=(s/'vectors').read_bytes()
    i=0
    while i<len(b):
        k,n,m=struct.unpack_from('<III',b,i)
        yield k,b[i:i+12+n+m]
        i+=12+n+m
def test(i,b):
    literal=''.join('\\x%02x'%x for x in b)
    return f'''pub fn test_gd_corpus_{i}() -> u32:
\tfacets no_gc, fuel
\tvar w: FixedArray[u32, 16384]=fixed_new()
\tvar buf: FixedArray[u8, 4096]=fixed_new()
\treturn gd_replay(edit w: w.as_mut_slice(), edit buf: buf.as_mut_slice(), data: b"{literal}")
'''
if __name__=='__main__':
    data=collections.defaultdict(list)
    for k,b in split():data[k].append(b)
    cases=[]
    for k,group in sorted(data.items()):
        print(k,len(group),sum(map(len,group)),max(map(len,group)))
        if k==3:continue
        cases.append(test(k,b''.join(group[:60])))
    (s/'tests.lsrk').write_text(''.join(cases))
