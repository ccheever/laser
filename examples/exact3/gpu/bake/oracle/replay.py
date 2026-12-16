from pathlib import Path
import os,struct
s=Path(os.environ['S'])
def literal(raw):
    return 'b"'+''.join('\\x%02x'%x for x in raw)+'"'
def packed(numbers):
    if numbers=="-": return literal(b"")
    return literal(b''.join(struct.pack('<I',int(n)) for n in numbers.split(',')))
with (s/'replay.lsrk').open('w') as f:
    for part in Path('order').read_text().split()+['oracle/replay']:
        print(Path(part+'.lsrk').read_text(),file=f)
    for i,line in enumerate(Path('oracle/vectors').read_text().splitlines()):
        tag,*args=line.split()
        def raw(s):
            return literal(bytes.fromhex(s.replace('-','')))
        if tag=='coordinate':
            a,b=args
            expr=f'gb_compare(input: {packed(a)}, expected: {packed(b)})'
        elif tag=='command':
            op,target,mode,index,count,packet=args
            expr=f'gb_packet(op: {op}, target: {target}, mode: {mode}, index: {index}, count: {count}, expected: {raw(packet)})'
        elif tag=='compact':
            src,pairs,code,expected,data=args
            expr=f'gb_ranges(src: {raw(src)}, pairs: {packed(pairs)}, code: {code}, expected: {packed(expected)}, bytes: {raw(data)})'
        else:
            raise ValueError(line)
        print(f'pub fn test_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}',file=f)
