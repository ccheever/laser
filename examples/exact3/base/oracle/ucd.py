"""Compare committed Rust-core tables to a supplied Unicode 18.0.0 directory."""
import ast
from hashlib import sha256
from pathlib import Path
import sys

def rows(name):
    data = (Path(sys.argv[1])/(name+'.txt')).read_bytes()
    print(sha256(data).hexdigest(),name+'.txt')
    for line in data.decode().splitlines():
        line = line.split('#')[0].strip()
        if line:
            yield [f.strip() for f in line.split(';')]

def codepoints(s):
    a, b = map(lambda t:int(t,16), (s.split('..')[0], s.split('..')[-1]))
    return range(a,b+1)

def table(name):
    return ast.literal_eval(next(line.split('=',1)[1] for line in source
                                 if line.startswith('const BASE_'+name+':')))

source = Path(sys.argv[2] if len(sys.argv)>2 else 'text.lsrk').read_text().splitlines()
props = bytearray(0x110000)
letters = {}
flags = {'Alphabetic':1,'White_Space':4,'Uppercase':16,'Lowercase':32,
         'Cased':64,'Case_Ignorable':128}
for name in ['DerivedCoreProperties','PropList']:
    for s,kind,*_ in rows(name):
        if kind in flags:
            for x in codepoints(s):
                props[x] |= flags[kind]
for row in rows('UnicodeData'):
    x = int(row[0],16)
    if row[2].startswith('N'):
        props[x] |= 2
    if row[2]=='Cc':
        props[x] |= 8
    if row[12] or row[13]:
        letters[x] = ([int(row[13],16)] if row[13] else [x],
                      [int(row[12],16)] if row[12] else [x])
for key,lo,_,hi,cond,*_ in rows('SpecialCasing'):
    if not cond:
        letters[int(key,16)] = [[int(v,16) for v in s.split()] for s in [lo,hi]]
expected = bytearray()
context = bytearray()
prev = None
for x, bits in enumerate(props):
    if 0xd800<=x<=0xdfff:
        continue
    k = 2 if bits&128 else 1 if bits&64 else 0
    if k!=prev:
        context.extend(x.to_bytes(3,'little')+bytes([k]))
        prev=k
    if x in letters and any(t!=[x] for t in letters[x]):
        expected.extend(x.to_bytes(3,'little'))
        for group in letters[x]:
            expected.extend(b''.join(v.to_bytes(3,'little') for v in group).ljust(9,b'\0'))
assert expected==table('PAIRS')
assert context==table('CONTEXT')
if any(s.startswith('const BASE_PAGES:') for s in source):
    pages, data = table('PAGES'), table('FLAGS')
    for x,b in enumerate(props):
        f = data[pages[x>>8]*256+(x&255)]
        assert (f&63)==(b&63) and bool(f&128)==bool(b&192),hex(x)
        assert bool(f&64)==(x in letters and any(t!=[x] for t in letters[x])),hex(x)
print('checked',len(expected)//21,'mappings and',len(context)//4,'context runs')
