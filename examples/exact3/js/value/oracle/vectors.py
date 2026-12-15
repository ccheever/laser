import collections
import os
import struct
from pathlib import Path

d=Path(os.environ['LANE_ROOT'])/'scratch'
def records():
    with (d/'vectors').open('rb') as f:
        while op:=f.read(1):
            parts=[]
            for _ in range(3):
                n=struct.unpack('<I',f.read(4))[0]
                parts.append(f.read(n))
                assert len(parts[-1])==n
            yield op[0],*parts

if __name__=='__main__':
    counts=collections.Counter()
    for op,a,b,w in records():
        counts[op]+=1
        if not op: print(a.decode())
    print(counts)
