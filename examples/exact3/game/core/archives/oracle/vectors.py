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
