"""Audit the vendored mapping constants from the three files under a local UCD 18 directory."""
from pathlib import Path
import hashlib,sys
ucd=Path(sys.argv[1])
def rows(file):
    data=(ucd/file).read_bytes()
    print('// '+file+' '+hashlib.sha256(data).hexdigest())
    for line in data.decode().splitlines():
        body=line.split('#')[0].strip()
        if body: yield [v.strip() for v in body.split(';')]
print('// Unicode 18.0.0. https://www.unicode.org/Public/18.0.0/ucd/')
print('// © 2026 Unicode, Inc. https://www.unicode.org/license.txt')
pairs={}
for f in rows('UnicodeData.txt'):
    if f[12] or f[13]:
        pairs[int(f[0],16)]=([int(f[13] or f[0],16)],[int(f[12] or f[0],16)])
for f in rows('SpecialCasing.txt'):
    if not f[4]:
        pairs[int(f[0],16)]=tuple([int(n,16) for n in field.split()] for field in (f[1],f[3]))
kinds=bytearray(0x110000)
for f in rows('DerivedCoreProperties.txt'):
    if f[1] not in ('Case_Ignorable','Cased'): continue
    bounds=f[0].split('..')
    for cp in range(int(bounds[0],16),int(bounds[-1],16)+1):
        kinds[cp]=max(kinds[cp],2 if f[1]=='Case_Ignorable' else 1)
def word(n): return n.to_bytes(3,'little')
def emit(name,data):
    print('const '+name+': Slice[u8]=b"'+''.join(f'\\x{x:02x}' for x in data)+'"')
table=bytearray()
for cp,(lower,upper) in sorted(pairs.items()):
    table+=word(cp)
    for mapping in (lower,upper):
        assert 1<=len(mapping)<=3
        table+=b''.join(map(word,mapping)).ljust(9,b'\0')
emit('BASE_PAIRS',table)
emit('BASE_CONTEXT',b''.join(word(i)+bytes([k]) for i,k in enumerate(kinds) if not i or k!=kinds[i-1]))
