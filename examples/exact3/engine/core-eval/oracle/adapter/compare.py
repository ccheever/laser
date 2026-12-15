"""Compare recorded Rust outputs with a new execution through the K ABI."""
import os
from pathlib import Path
import struct

root=Path(os.environ["S"])
def corpus(folder):
    return {p.name:p.read_bytes() for p in (root/folder/"vectors").iterdir() if p.is_file()}

def rows(data):
    while data:
        lengths=struct.unpack_from('<IIII', data,28)
        n=44+sum(lengths)
        assert n<=len(data)
        yield data[:n]
        data=data[n:]

reference=corpus("ref")
actual=corpus("adapter")
assert reference.keys()==actual.keys()
count=0
for name, expected in sorted(reference.items()):
    got=actual[name]
    if name.endswith('.data'):
        assert expected==got, name
        continue
    want=list(rows(expected))
    test=list(rows(got))
    assert len(want)==len(test)>0,name
    for i,(a,b) in enumerate(zip(want,test)):
        if a!=b and name=='rem.bin' and a[:-8]==b[:-8]:
            # The remainder contract identifies all NaN payloads.
            import math
            if all(math.isnan(struct.unpack_from('<d',v,len(v)-8)[0]) for v in (a,b)):
                continue
        assert a==b, (name,i,a[-100:],b[-100:])
    count+=len(want)
print(count, "vectors through the adapter")
