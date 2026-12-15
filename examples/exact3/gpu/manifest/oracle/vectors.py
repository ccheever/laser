import collections, os, struct
from pathlib import Path
S=Path(os.environ['S'])
def vectors():
    b=(S/'vectors').read_bytes()
    p=0
    while p<len(b):
        op,cfg,n,status,m,k=struct.unpack_from('<6I',b,p)
        p+=24
        yield op,cfg,b[p:p+n],status,b[p+n:p+n+m],b[p+n+m:p+n+m+k].decode()
        p+=n+m+k
    assert p==len(b)

if __name__=='__main__':
    v=list(vectors())
    print(len(v),collections.Counter(x[0] for x in v))
    print(len(set(x[-1] for x in v if '::' in x[-1])))
