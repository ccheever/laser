from pathlib import Path
import os,struct
s=Path(os.environ['S'])
def literal(raw):
    return 'b"'+''.join('\\x%02x'%x for x in raw)+'"'
def packed(numbers):
    return literal(b''.join(struct.pack('<I',int(n)) for n in numbers.split(',')))
with (s/'replay.lsrk').open('w') as f:
    for part in Path('order').read_text().split()+['oracle/replay']:
        print(Path(part+'.lsrk').read_text(),file=f)
    for i,line in enumerate(Path('oracle/vectors').read_text().splitlines()):
        tag,a,b=line.split()
        assert tag=='coordinate'
        print(f'pub fn test_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn gb_compare(input: {packed(a)}, expected: {packed(b)})',file=f)
