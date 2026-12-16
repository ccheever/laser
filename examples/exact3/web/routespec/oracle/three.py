from pathlib import Path
import struct,sys
def literal(data):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in data)+'"'

def cases(data):
    while data:
        op=data[0]
        n,=struct.unpack_from('<I',data,1)
        size,=struct.unpack_from('<I',data,5+n)
        yield op,data[5:5+n],data[n+9:n+9+size]
        data=data[n+9+size:]

def replay(path):
    """Data-driven K replay: oracle/expect.lsrk holds the checks, and each
    generated test frames one chunk of one operation's captured cases."""
    by_op={}
    for op,d,answer in cases(path.read_bytes()):
        by_op.setdefault(op,[]).append((d,answer))
    result=[Path(__file__).with_name('expect.lsrk').read_text()]
    for op in sorted(by_op):
        chunks=[[]]
        for case in by_op[op]:
            size=sum(len(d)+len(a) for d,a in chunks[-1])
            if chunks[-1] and (len(chunks[-1])>=64 or size>=120000):
                chunks.append([])
            chunks[-1].append(case)
        for k,chunk in enumerate(chunks):
            data=b''.join(struct.pack('<I',len(d))+d+struct.pack('<I',len(a))+a for d,a in chunk)
            maxd=max(len(d) for d,_ in chunk)
            maxa=max(len(a) for _,a in chunk)
            result.extend([f'pub fn test_web_routespec_{path.stem}_{op}_{k}() -> bool:', '\tfacets no_gc, fuel',
                           f'\tvar dst: FixedArray[u8,{max(maxa*3+64 if op in (1,2,13,14) else maxa,1)}]=fixed_new()',
                           f'\tvar tmp: FixedArray[u8,{maxa+maxd+1024 if op in (0,1,2,4,6,13,14) else 1}]=fixed_new()',
                           f'\tvar space: FixedArray[u32,{max(maxd*2,1024) if op==0 else 1}]=fixed_new()',
                           f'\treturn web_routespec_expect_all(op: {op}, data: {literal(data)}, edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit space: space.as_mut_slice())'])
    return ('\n'.join(result)+'\n').expandtabs(2)


def unique(raw):
    ordered=sorted(set(cases(raw)))
    return b''.join(struct.pack('<BI',op,len(d))+d+struct.pack('<I',len(a))+a for op,d,a in ordered)
