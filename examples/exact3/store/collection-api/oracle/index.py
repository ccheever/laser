import os,struct
from collections import Counter
from pathlib import Path
s=Path(os.environ["LANE_ROOT"])/'scratch'
def rows():
 with open(s/'vectors','rb') as f:
    while header:=f.read(13):
        op,n,e,m=struct.unpack('<BIII',header)
        data=f.read(n+m)
        assert len(data)==n+m
        yield op,header+data
if __name__=='__main__':
    a=Counter()
    b=Counter()
    for op,data in rows():
        a[op]+=1
        b[op]+=len(data)
    for k in sorted(a):print(k,a[k],b[k])
