"""Emit the full stream plus bounded test functions, one entry per captured call."""
from check import D, pairs
from collections import Counter
from pathlib import Path
import hashlib
import json
import struct

LIMIT = 1048576
BINS = 32

def packed(row):
    data = row[5:]
    return struct.pack('<9I', *row[:4], *map(len, data)) + b''.join(data)

def minimum(row):
    return 4*(4096 + 96*len(row[5]) + len(row[6]) + 12*(len(row[7])+len(row[8])))

def group(row):
    name = row[4].decode()
    if '::' in name:
        return name.split('::')[0]
    return name if name in ('documents','seeded_boundaries') else 'other'

def emit():
    stats = Counter()
    groups = {}
    seen = set()
    rows = []
    words = 0
    with (D/'vectors.bin').open('wb') as stream:
        for row, alt in pairs():
            stream.write(packed(row))
            seen.add(row[4].decode())
            words = max(words,8192+128*len(row[5])+64*sum(map(len,row[6:9])))
            assert bool(alt)==(minimum(row)>LIMIT)
            current = alt or row
            assert current[0]==row[0] and current[4]==row[4] and minimum(current)<=LIMIT
            mode = 'smaller' if alt else 'original'
            stats[mode]+=1
            groups.setdefault(group(row),Counter())[mode]+=1
            rows.append((minimum(current),len(current[5]),packed(current)))
    source = (D/'md.lsrk').read_text()
    jobs = [[] for _ in range(BINS)]
    buf = bytearray()
    size = work = 0
    index = 0
    def flush():
        nonlocal size,work,index
        if buf:
            jobs[index%BINS].append((index,size,bytes(buf)))
            index+=1
            buf.clear()
            size=work=0
    # Group like-sized scratch regions, distributing costly batches across jobs.
    for cap,n,data in sorted(rows,reverse=True):
        if work+n+16>5500 or len(buf)+len(data)>32768:flush()
        buf.extend(data)
        size=max(size,cap)
        work+=n+16
    flush()
    shards=[]
    for j,job in enumerate(jobs):
        path=D/f'pilot_{j}.lsrk'
        with path.open('w') as f:
            f.write(source+'\n')
            for i,size,data in job:
                lit=''.join('\\x%02x'%x for x in data)
                f.write(f'\npub fn test_md_vectors_{i}() -> u32:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u32,{size//4}]=fixed_new()\n\treturn md_replay(data: b"{lit}", edit w: w.as_mut_slice())\n')
        shards.append(dict(file=path.name,tests=len(job),sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
    (D/'sizes').write_text(f"{words} {len(rows)} {len(rows)}")
    report=dict(total=len(rows),words=words,pilot=stats,groups=groups,tests=index,shards=shards,
        cases=sorted(seen),policy="Both native arms and Wasm run every original input. Each call also runs through laser test. A conservative 1,048,576-byte replay budget covers 2,688 source bytes at 96 words per byte plus 4,096 fixed words. Only larger calls use a fresh Rust answer for a smaller input on the same operation. Reduce periodic runs, preserve nesting beyond 32, and keep footnote order. For corpus reads use the document's block and inline families. For edit and reveal keep the local line, UTF-16 caret and fence context. Full-document interactions and stress scale are tested on the full-input arms.")
    (D/'manifest.json').write_text(json.dumps(report,indent=2)+'\n')
    print(len(rows),'vectors',stats,'in',index,'tests over',BINS,'shards')

if __name__=='__main__':emit()
