"""Check both scalar properties against the running Rust toolchain."""
from pathlib import Path
import re,sys,struct
raw=Path(sys.argv[1]).read_bytes()
assert len(raw)==0x110000
base=Path('vendor/base/text.lsrk').read_text()
def table(name):
    s=re.search(r'const BASE_'+name+r': Slice\[u8\]=b"(.*?)"',base)[1]
    return bytes.fromhex(s.replace('\\x',''))
pages,flags=table('PAGES'),table('FLAGS')
edges=[]
on=False
for n,mask in enumerate(raw):
    if (mask&1)!=on:
        edges.append(n)
        on=not on
    assert (flags[pages[n>>8]*256+(n&255)]&1)==mask>>1,n
if on:edges.append(len(raw))
data=b''.join(struct.pack('<I',edge) for edge in edges)
src='// Alternating start and exclusive end of Unicode debug escapes.\n'
src+='const CA_ESCAPES: Slice[u8]=b"'+''.join('\\x%02x'%v for v in data)+'"\n'
p=Path('data/escapes.lsrk')
if sys.argv[2:]==['--generate']:
    p.write_text(src)
else:
    assert p.read_text()==src,'debug escape ranges disagree with rustc'
print('1112064 Unicode scalar values checked')
