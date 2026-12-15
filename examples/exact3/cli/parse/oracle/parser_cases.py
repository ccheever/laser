import json
from pathlib import Path
from struct import pack
from replay import lit

def u(n):
    return pack('<I',n)

def strings(items):
    return b''.join(u(len(s.encode()))+s.encode() for s in items)

def loan(items):
    head=u(len(items))
    data=b''
    for s in items:
        head+=u(4+4*len(items)+len(data))
        data+=strings([s])
    return head+data


def line_tests(oracle):
    cases,near=json.loads((oracle/'line.json').read_text())
    tests=[]
    for i,(args,text,spans,end,whole,without,changed) in enumerate(cases):
        n=len(spans)
        size=4+4*n
        line=u(n)+b''.join(u(size+r['start']) for r in spans)+text.encode()
        L=len(line)
        tests.extend([f'pub fn test_xcli_line_{i}() -> bool:',
                      f'\tlet args={lit(loan(args))}',f'\tvar buf: FixedArray[u8, {L}]=fixed_new()',
                      f'\tif xcli_line(args:, edit dst: buf.as_mut_slice().take_mut({L-1}))!={L}: return false',
                      f'\tif xcli_line(args:, edit dst: buf.as_mut_slice())!={L}: return false',
                      f'\tlet line=buf.as_slice()', f'\tif not line.eq_at(0,{lit(line)}): return false',
                      '\tvar dst: FixedArray[u32, 4]=fixed_new()',
                      f'\tif xcli_span(line:, first: {n+1}, last: 0, edit dst: dst.as_mut_slice()): return false',
                      f'\tif xcli_span(line:, first: 0, last: {n+1}, edit dst: dst.as_mut_slice()): return false',
                      '\tif xcli_span(line:, first: 0, last: 0, edit dst: dst.as_mut_slice().take_mut(3)): return false'])
        for a,b,r in [(j,j,r) for j,r in enumerate(spans+[end])]+[(0,n-1,whole)]:
            tests.append(f'\tif not xcli_span(line:, first: {a}, last: {b}, edit dst: dst.as_mut_slice()): return false')
            tests.append('\tif '+' or '.join(f'dst[{j}]!={r[k]}' for j,k in enumerate(('start','end','line','column')))+': return false')
        tests.extend(['\tvar omit: FixedArray[u32, 3]=fixed_new()', '\tomit[0]=1','\tomit[1]=3','\tomit[2]=5',
                      '\tvar result: FixedArray[u8, 256]=fixed_new()'])
        for out,d,r in [(without,3,4294967295),(changed,0,n-1)]:
            raw=strings(out)
            tests.append(f'\tif xcli_edit_line(line:, omit: omit.as_slice().take({d}), replace: {r}, text: {lit("東京")}, edit dst: result.as_mut_slice())!={len(raw)}: return false')
            tests.append(f'\tif not result.as_slice().eq_at(0,{lit(raw)}): return false')
        tests.append('\treturn true')
    for i,(word,candidates,expected) in enumerate(near):
        tests.extend([f'pub fn test_xcli_nearest_{i}() -> bool:', '\tfacets fuel',
                      '\tvar row: FixedArray[u32, 32]=fixed_new()',
                      f'\treturn xcli_nearest(word: {lit(word)}, candidates: {lit(loan(candidates))}, edit row: row.as_mut_slice())=={expected if expected is not None else -1}'])
    tests.extend(['pub fn test_xcli_nearest_short() -> bool:', '\tfacets fuel',
                  '\tvar row: FixedArray[u32, 3]=fixed_new()',
                  f'\treturn xcli_nearest(word: b"abc", candidates: {lit(loan(["abc"]))}, edit row: row.as_mut_slice())==-2'])
    return '\n'.join(tests)+'\n'
