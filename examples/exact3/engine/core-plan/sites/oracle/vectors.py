from pathlib import Path
import struct

def literal(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def clock_suite():
    s='\n@export_abi\npub fn test_cp_sites_clock() -> bool:\n'
    for row in Path('oracle/clock.tsv').read_text().splitlines():
        case,want=row.split('\t')
        s+=f'\tif cp_clock_minutes({literal(case.encode())})!={want}: return false\n'
    return s+'\treturn true\n'

def replay(trace,index):
    return f'\n@export_abi\npub fn test_cp_sites_trace_{index}() -> u32:\n\tfacets fuel\n\treturn cp_sites_replay({literal(trace)})\n'

def suite():
    s=Path('oracle/replay.lsrk').read_text()+Path('oracle/private.lsrk').read_text()
    for i,trace in enumerate(Path('oracle/sample.hex').read_text().splitlines()):
        s+=replay(bytes.fromhex(trace),i)
    return s

def unpack(trace):
    size,code=struct.unpack_from('<II',trace)
    start=8+4*size
    facts=struct.unpack_from(f'<{size}I',trace,8)
    end=len(trace)-code
    ops=[]
    while start<end:
        op,id,a,b,n=struct.unpack_from('<5I',trace,start)
        row=struct.unpack_from(f'<{n}I',trace,start+20)
        ops.append((op,id,a,b,row))
        start+=20+4*n
    assert start==end
    return facts,ops

def pick(paths):
    # Minimize duplicate work under the Pilot's per-test step ceiling.
    # Preserve the oracle's bytes and ordering within each chosen trace.
    samples=[]
    features=set()
    for path in sorted(paths,key=lambda p:(p.stat().st_size,p.name)):
        trace=path.read_bytes()
        if len(trace)>14000: continue
        p,ops=unpack(trace)
        if len(p)>480 or p[0]>9: continue
        keys={(op,a if op in (9,12,22,26) else 0,b,tuple(v) if op not in (7,8,33) else (bool(v[0]),)) for op,i,a,b,v in ops}
        if not keys-features: continue
        samples.append((keys,trace))
        features|=keys
    while features:
        keys,trace=max(samples,key=lambda item:len(item[0]&features))
        yield trace
        features-=keys

def digest(folder):
    import hashlib
    h=hashlib.sha256()
    count=0
    files=list(folder.iterdir())
    # Admission can visit a plan many times. Hash each distinct response
    # stream, independently of Rust's map hash and test scheduling order.
    for d in sorted(hashlib.sha256(f.read_bytes()).digest() for f in files):
        h.update(d)
    from collections import Counter
    operations=Counter()
    for f in files:
        ops=unpack(f.read_bytes())[1]
        operations.update(op for op,*_ in ops)
        count+=len(ops)
    return dict(plans=len(files),replies=count,sha256=h.hexdigest(),
                operations={str(k):operations[k] for k in sorted(operations)})
