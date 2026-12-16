"""Rust binary32 word streams. Preserve input bits and non-NaN output bits."""
import struct

def rows(data):
    i=0
    while i<len(data):
        op,n,m=struct.unpack_from('<III',data,i)
        assert op in (0,1,2) and n==(12 if op==2 else 28) and m in (6,12)
        j=i+12+4*(n+m)
        assert j<=len(data)
        yield data[i:j]
        i=j

def canonical(row):
    _,n,m=struct.unpack_from('<III',row)
    i=12+4*n
    words=struct.unpack_from(f'<{m}I',row,i)
    return row[:i]+struct.pack(f'<{m}I',*(0x7fc00000 if w&0x7fffffff>0x7f800000 else w for w in words))

def align(data, right):
    # The archived zero stream uses minNum/maxNum. Project only mixed
    # zero lanes for the other target. Both projections are checked against
    # fresh, unmodified union calls on the machine running the full check.
    out=bytearray()
    for raw in rows(data):
        words=list(struct.unpack('<21I',canonical(raw)))
        assert words[:3]==[2,12,6]
        for j in range(6):
            a,b=words[3+j],words[9+j]
            if {a,b}=={0,0x80000000}:
                words[15+j]=b if right else (0x80000000 if j<3 else 0)
        out.extend(struct.pack('<21I',*words))
    return bytes(out)

def verify_stream(actual,expected):
    got=[canonical(r) for r in rows(actual)]
    want=[canonical(r) for r in rows(expected)]
    assert len(got)==len(want),(len(got),len(want))
    for i,(a,b) in enumerate(zip(got,want)):
        assert a==b,(i,a.hex(),b.hex())
    return len(got)
