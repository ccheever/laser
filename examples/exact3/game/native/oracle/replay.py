from pathlib import Path
import sys

def literal(h):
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
    else:
        raise ValueError(op)

def program(files):
    source=''.join(Path(f+'.lsrk').read_text()+'\n' for f in files)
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
