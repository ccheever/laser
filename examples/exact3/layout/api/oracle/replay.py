"""Lossless grouping for laser test. Expected words never come from K."""
from collections import Counter
import struct


WIDTH = {1:19,2:3,3:3,4:2,5:9,6:6,7:6,8:49,9:16,10:30,11:38,12:59,13:11,16:14,17:3,22:5,23:64}


def delta(a, b):
    return tuple((y-x) & 0xffffffff for x, y in zip(a, b))


def encode(rows, n):
    words = []
    i = 0
    while i < len(rows):
        base = rows[i]
        end = i + 1
        if end < len(rows):
            step = delta(base, rows[end])
            while end < len(rows) and delta(rows[end-1], rows[end]) == step:
                end += 1
        if end-i < 3:
            end = i+1
        words.append(n | ((len(base)-n)<<8) | ((end-i)<<16))
        words.extend(base)
        if end-i > 1:
            words.extend(step)
        i = end
    return struct.pack(f"<{len(words)}I", *words)


def tests(wire, tags):
    data = wire.read_bytes()
    grouped = {}
    counts = Counter()
    for row in struct.iter_unpack("<129I",data):
        tag = row[0]
        if tag not in tags:
            continue
        n = WIDTH[tag]
        if tag==23: n=4+(row[3]+3)//4
        assert not any(row[n:64]) and 0 < row[64] <= 64
        grouped.setdefault((tag, row[64], n), []).append(row[:n]+row[65:65+row[64]])
        counts[tag] += 1
    assert set(counts) == set(tags)
    source = []
    for (tag, size, n), rows in grouped.items():
        if tag in (2, 9):
            rows.sort(key=lambda row: (row[2 if tag==2 else 6:n],row[1:]))
        chunk = 1024 if tag in (2, 9, 22) else 128
        for start in range(0,len(rows),chunk):
            block = rows[start:start+chunk]
            binary = encode(block,n)
            literal = "".join(f"\\x{b:02x}" for b in binary)
            source.append(f'fn test_la_vectors_{tag}_{size}_{n}_{start}() -> u32:\n\tfacets no_gc, fuel\n\treturn la_replay(data: b"{literal}", count: {len(block)})\n')
    print(f"laser test replay of {sum(counts.values())} rows in {len(source)} groups",flush=True)
    return "\n".join(source), dict(sorted(counts.items()))
