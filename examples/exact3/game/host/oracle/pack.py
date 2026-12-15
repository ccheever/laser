"""Embed full binary vectors. The expansion happens inside each of the three arms."""
from pathlib import Path
import struct, re, hashlib, collections
def u(n): return struct.pack("<I",n)
def pack(s):
    out=b""
    p=0
    for m in re.finditer(rb"(.{1,4})\1{12,}",s,flags=re.S):
        if p<m.start(): out+=u(m.start()-p)+b"\0"+s[p:m.start()]
        out+=u(len(m[0]))+bytes([len(m[1])])+m[1]
        p=m.end()
    if p<len(s): out+=u(len(s)-p)+b"\0"+s[p:]
    return out
data=Path("answers").read_bytes()
pos=0
groups=[]
chunk=b""
counts=collections.Counter()
while pos<len(data):
    n=int.from_bytes(data[pos:pos+4],"little")
    stop=pos+n+4
    i=pos+4
    while i<stop:
        op,a,b,c,k,m=struct.unpack_from("<BQQQII",data,i)
        counts[op]+=1
        i+=33+k+m
    assert i==stop
    if len(chunk)+n>24000 and chunk:
        groups.append(chunk)
        chunk=b""
    chunk+=data[pos:stop]
    pos=stop
groups.append(chunk)
with open("embedded.lsrk","w") as f:
    for i,chunk in enumerate(groups):
        coded=pack(chunk)
        assert len(chunk)<=360000
        def lit(s):
            return 'b"'+''.join('\\x%02x'%x for x in s)+'"'
        f.write(f'pub fn test_gh_vector_{i}() -> bool:\n\tfacets no_gc\n')
        if len(coded)<len(chunk):
            f.write(f'\treturn gh_packed(packed: {lit(coded)}, expected: {len(chunk)})\n')
        else:
            f.write(f'\treturn gh_replay(src: {lit(chunk)})==0\n')
print(sum(counts.values()),"operations after coalescing,",len(groups),"groups, sha256",hashlib.sha256(data).hexdigest())
