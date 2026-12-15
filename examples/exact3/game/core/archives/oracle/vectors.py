"""Keep complete ordered Rust traces in scratch and pin their digests and small replay."""
from pathlib import Path
from io import BytesIO
from hashlib import sha256
import struct
def word(f):
    return int.from_bytes(f.read(4),'little')
def blob(f):
    return f.read(word(f))
def records(path):
    f=BytesIO(path.read_bytes())
    while f.tell()<path.stat().st_size:
        yield BytesIO(blob(f))
def k(data):
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'
with open('vectors.tsv','w') as w:
    for p in sorted(Path('trace').iterdir()):
        print(p.name,len(list(records(p))),sha256(p.read_bytes()).hexdigest(),sep='\t',file=w)
v=next(records(next(Path('trace').glob('assembly-auto::autosave_assemble*'))))
prefix=blob(v)
reads=[]
for i in range(word(v)):
    key=blob(v)
    assert v.read(1)==b'\1'
    reads.append((key,blob(v)))
assert v.read(1)==b'\1'
expected=blob(v)
assert reads[0][0]==prefix+b'-r-a' and reads[1][0].endswith(b'01')
root,delta,bad=[b for _,b in reads]
with open('small.lsrk','w') as w:
    for name,b in [('ROOT',root),('DELTA',delta),('BROKEN',bad),('EXPECTED',expected)]:
        print(f'const GC_AR_TEST_{name}: Slice[u8]={k(b)}',file=w)
v=next(records(Path('trace/compact-tiny')))
src=blob(v)
assert v.read(1)==b'\1'
with open('small.lsrk','a') as w:
    print('const GC_AR_TEST_SAVE: Slice[u8]='+k(src),file=w)
    print('const GC_AR_TEST_COMPACT: Slice[u8]='+k(blob(v)),file=w)
v=next(records(next(Path('trace').glob('assembly-frozen_cases::frozen_snapshot_send*'))))
assert blob(v)==b'content'
assert word(v)==3
assert blob(v)==b'content-r-a' and v.read(1)==b'\1'
with open('small.lsrk','a') as w:
    print('const GC_AR_TEST_CONTENT: Slice[u8]='+k(blob(v)),file=w)

# One row per refused compact operation on a prefix or one-byte change
# of the small save. No dependence on K output when harvesting.
import re
why={'a length within the bytes':2,'a count within the bytes':3,
     'a count whose entries fit in the remaining bytes':9,'a shape':6}
rows=bytearray()
for v in records(Path('trace/compact-tiny')):
    b=blob(v)
    if v.read(1)==b'\1': continue
    message=blob(v).decode()
    diff=[i for i,(a,c) in enumerate(zip(src,b)) if a!=c]
    assert len(diff)<=1 and (not diff or src[diff[0]]^b[diff[0]]==255)
    pos=diff[0] if diff else 65535
    at=reason=ty=tag=0
    if message=='NotASave': code=20
    elif message.startswith('Decode('):
        at=int(re.search(r'at: (\d+)',message)[1])
        code=1
        if 'Invalid' in message:
            code=2
            reason=why[re.search(r'what: "([^"]+)"',message)[1]]
    elif message.startswith('Version') or message.startswith('Chance'):
        code=21 if message.startswith('Version') else 22
        ty=int(re.search(r'saved: (\d+)',message)[1])
    else:
        assert message.startswith('UnknownStorage')
        code=10
        ty,tag=map(int,re.findall(r'\d+',message))
    rows.extend(struct.pack('<HHBBHQB',len(b),pos,code,reason,at,ty,tag))
with open('refusals.lsrk','w') as w:
    print('const GC_AR_REFUSALS: Slice[u8]='+k(rows),file=w)
Path('refusals.count').write_text(str(len(rows)//17))
