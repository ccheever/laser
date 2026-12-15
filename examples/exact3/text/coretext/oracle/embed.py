import gzip, struct, sys
from pathlib import Path
data=gzip.decompress(Path(sys.argv[1]).read_bytes())
p=start=count=0
while p<len(data):
    size,n,m=struct.unpack_from('<III',data,p)
    p+=24+size+2*n+4*m
    if p-start>12288 or p==len(data):
        print(f'pub fn test_ct_utf_{count}() -> bool:')
        print('\treturn ct_replay(b"'+''.join('\\x%02x'%x for x in data[start:p])+'")')
        start=p
        count+=1
assert p==len(data) and count
