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
    # Identical frames at different ticks can share a literal. Each
    # observation still has a separate test, in the harvested order.
    large = {}
    for i, row in enumerate(harvest()):
        if len(row[-2])<=500 and len(row[-1])<=1024:
            yield emit(i, row, literal)
            continue
        tick, *fields = row
        key = tuple(fields)
        first = key not in large
        fn = large.setdefault(key, f'gc_events_large{i}')
        body = ''
        if first:
            expr = call('large', ('tick', *fields), literal)
            body = f'fn {fn}(tick: u64) -> bool:\n\treturn {expr}\n'
        yield body + f'pub fn test_gc_events_admit{i}() -> bool:\n\treturn {fn}(tick: {tick})\n'


def call(size, row, literal):
    t, f, x, q, c, a, b, d = row
    return (f'gc_events_test_{size}(src: {literal(b)}, tick: {t}, fold: {str(bool(f)).lower()}, '
            f'fault: {x}, queued: {q}, cleared: {c}, args: {a}, want: {literal(d)})')


def emit(index, row, literal):
    expr = call('admit', row, literal)
    return f'pub fn test_gc_events_admit{index}() -> bool:\n\treturn {expr}\n'
