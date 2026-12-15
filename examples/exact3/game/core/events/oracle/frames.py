import struct
from pathlib import Path


def harvest():
    data = Path('trace.bin').read_bytes()
    offset = 0
    while offset < len(data):
        t,f,x,q,c,a,n,m = struct.unpack_from('<8Q', data, offset)
        offset += 64
        yield t,f,x,q,c,a,data[offset:offset+n],data[offset+n:offset+n+m]
        offset += n+m
    assert offset == len(data)


def examples(literal):
    seen = set()
    for t,f,x,q,c,a,b,d in harvest():
        if len(b)>500 or len(d)>1024:
            continue
        key = (t,f,x,q,c,a,b,d)
        if key in seen:
            continue
        seen.add(key)
        yield emit(len(seen),key,literal)


def emit(index,key,literal):
        t,f,x,q,c,a,b,d=key
        return (f'pub fn test_gc_events_admit{index}() -> bool:\n'
               f'\treturn gc_events_test_admit(src: {literal(b)}, tick: {t}, fold: {str(bool(f)).lower()}, '
               f'fault: {x}, queued: {q}, cleared: {c}, args: {a}, want: {literal(d)})\n')
