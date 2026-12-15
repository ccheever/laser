from pathlib import Path
import sys

def literal(h):
    if h=="-": h=""
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'

def replay(line):
    op,*row=line.split()
    if op in ('metrics','invalid'):
        w,h=row[:2]
        data=literal(row[2] if op=='metrics' else '010203')
        call=f'gn_metrics(rgba: {data}, width: {w}, height: {h}, edit bits: a.as_mut_slice())'
        yield 'var a: FixedArray[u32, 8]=fixed_new()'
        if op=='invalid':
            yield 'a[0]=123'
            yield f'return {call}==1 and a[0]==123'
        else:
            yield f'if {call}!=0: return false'
            yield 'return '+' and '.join(f'a[{i}]=={x}' for i,x in enumerate(row[3:]))
    elif op in ('png','envelope'):
        size=len(row[-1])//2
        yield f'var dst: FixedArray[u8, {size}]=fixed_new()'
        if op=='png':
            w,h,flip,pix,_=row
            fn=f'gn_held_png(pixels: {literal(pix)}, width: {w}, height: {h}, flipped: {flip}, '
        else:
            fn=f'gn_envelope(save: {literal(row[0])}, prefs: {literal(row[1])}, '
        yield f'if {fn}edit dst: dst.as_mut_slice().take_mut({size-1}))!={size}: return false'
        yield 'if dst[0]!=0: return false'
        yield f'if {fn}edit dst: dst.as_mut_slice())!={size}: return false'
        yield f'return dst.as_slice().eq_at(0, {literal(row[-1])})'
    elif op=='parts':
        yield 'var a: FixedArray[u32, 3]=fixed_new()'
        yield f'if gn_parts(bytes: {literal(row[0])}, edit ends: a.as_mut_slice())!={row[1]}: return false'
        ends=row[2:] or [0,0,0]
        yield 'return '+' and '.join(f'a[{i}]=={x}' for i,x in enumerate(ends))
    else:
        raise ValueError(op)

def joined(files):
    deps={'png':['vendor/base/checksum']}
    names=list(dict.fromkeys(d for f in files for d in deps.get(f,[])))+files
    return ''.join(Path(f+'.lsrk').read_text()+'\n' for f in names)

def program(files):
    source=joined(files)
    for f in files:
        p=Path('oracle',f+'.txt')
        if p.exists():
            for i,line in enumerate(p.read_text().splitlines()):
                source+=f'pub fn test_gn_{f}_{i}() -> bool:\n'
                source+=''.join('\t'+s+'\n' for s in replay(line))
        p=Path('oracle',f+'_test.lsrk')
        if p.exists(): source+=p.read_text()+'\n'
    return source

if __name__=='__main__':
    print(program(sys.argv[1:]))
