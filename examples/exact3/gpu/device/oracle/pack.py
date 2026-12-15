"""Share identical validated starting scenes within a Pilot batch."""
from struct import unpack_from,pack
def compress(group):
    prefix=None
    rows=[]
    for i,b in group:
        u=lambda pos:unpack_from('<I',b,pos)[0]
        end=12+u(4)
        p=40+4*u(36)
        n=u(p);p+=4
        for _ in range(n):p+=4+u(p)
        key=b[:4],b[12:p],b[end:end+20*n]
        if prefix==key and u(0)==3:
            tail=b[p:end]
            expected=b[end+20*n:]
            b=pack('<III',6,len(tail),len(expected))+tail+expected
        prefix=key
        rows.append(b)
    return b''.join(rows)
