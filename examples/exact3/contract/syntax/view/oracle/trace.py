"""Decode the boundary run. Preserve ordered K requests after the stock comparison."""
from collections import Counter
from pathlib import Path
import struct
def frames():
    b=Path('calls.bin').read_bytes()
    i=0
    def take(n):
        nonlocal i
        start=i
        i+=n
        assert i<=len(b)
        return b[start:i]
    def u32(): return int.from_bytes(take(4),'little')
    def words():
        n=u32()
        return struct.unpack(f'<{n}I',take(n*4))
    def data(): return take(u32())
    while i<len(b):
        yield (u32(),u32(),words(),data(),words(),words(),words(),data(),data(),
               u32(),u32(),words(),words(),data(),words())
if __name__=='__main__':
    items=list(frames())
    print(len(items),Counter(x[0] for x in items))
    print('max fields',*[max(len(x[i]) for x in items) for i in [2,3,5,6,7,8,13,14]])
    print('statuses',sorted(set(x[9] for x in items)))
