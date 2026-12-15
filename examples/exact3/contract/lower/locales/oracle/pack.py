"""One-time lossless CLDR encoding. No lookup, inheritance or joining here."""
import json, os, re, struct
from pathlib import Path
src=Path(os.environ['RUST_TREE'])/'contract/lower'
fields=re.findall(r'"(\w+)"',(src/'src/formats.rs').read_text().split('pub const FIELDS:')[1].split('];')[0])
assert len(fields)==38
locales=json.loads((src/'cldr/formats.json').read_text())['locales']
def word(x):
    return struct.pack('<I',x)
def string(s):
    data=s.encode()
    return word(len(data))+data
def rom(name,b):
    s=''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in b)
    print(f'const {name}: Slice[u8]=b"{s}"')
pool=bytearray(b'\0')
seen={}
def put(data):
    if data not in seen:
        seen[data]=len(pool)
        pool.extend(data)
    return word(seen[data])
def item(x):
    pieces=[x] if type(x)==str else x
    return put(word(len(pieces))+b''.join(put(string(p)) for p in pieces))
def field(x):
    if x is None: return word(0)
    if type(x)==dict:
        return put(word(0x80000000+len(x))+b''.join(word(int(i))+item(v) for i,v in x.items()))
    items=[x] if type(x)==str else x
    return put(word(len(items))+b''.join(item(v) for v in items))
index=bytearray()
for tag,row in sorted(locales.items(),key=lambda kv:kv[0].lower()):
    assert row.keys()<=set(fields)
    index.extend(put(string(tag)))
    index.extend(put(b''.join(field(row.get(key)) for key in fields)))
print('// CLDR 48 from contract/lower/cldr/formats.json. See oracle/pack.py.')
rom('CL_FORMATS_FIELDS','\0'.join(fields).encode())
rom('CL_LOCALES_INDEX',index)
rom('CL_LOCALES_POOL',pool)
