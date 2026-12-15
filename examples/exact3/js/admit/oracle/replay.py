"""Embed the Rust packets into K tests without interpreting their answers."""
import hashlib
import json
import os
import struct
from pathlib import Path

tmp = Path(os.environ['TMPDIR'])
data = (tmp / 'vectors.bin').read_bytes()
assert hashlib.sha256(data).hexdigest() == Path('oracle/vectors.sha256').read_text().strip()
def literal(bs):
    return 'b"'+''.join(chr(b) if 32 <= b < 127 and b not in (34,92)
                         else f'\\x{b:02x}' for b in bs)+'"'

sizes = (24,64,128,300,1600,40100)
calls = []
while data:
    o,g,w,n,m = struct.unpack_from('<BBBII',data)
    src = literal(data[11:11+n])
    answer = literal(data[11+n:11+n+m])
    assert m<=1024
    size = next(x for x in sizes if x>=n)
    calls.append(f'  if not ja_replay_{size}(s:{src},o:{o},g:{g},w:{w},answer:{answer}): return false')
    data=data[11+n+m:]
counts = {}
for name in ('matrix','boundaries','random','audit'):
    part = (tmp/(name+'.bin')).read_bytes()
    at = count = 0
    while at < len(part):
        n, m = struct.unpack_from('<II', part, at+3)
        at += 11+n+m
        count += 1
    assert at == len(part) and count
    counts[name] = count
assert len(calls) == sum(counts.values())
(tmp/'groups.json').write_text(json.dumps(counts))
with (tmp/'vectors.lsrk').open('w') as f:
    for size in sizes:
        print(f'''
fn ja_replay_{size}(s: Slice[u8], o, g, w: u32, answer: Slice[u8]) -> bool:
  facets no_gc, fuel
  var t: FixedArray[u32, {18*size+36}]=fixed_new()
  var buf: FixedArray[u8, {size}]=fixed_new()
  var dst: FixedArray[u8, 1024]=fixed_new()
  let n=ja_run(s:,origin:o,grants:g,rewrite:w!=0,edit t:t.as_mut_slice(),edit buf:buf.as_mut_slice(),edit dst:dst.as_mut_slice())
  if n!=answer.len: return false
  for i in 0..<n:
    if dst[i]!=answer[i]: return false
  return true''',file=f)
    for i in range(0,len(calls),16):
        print(f'\npub fn test_ja_vectors_{i}() -> bool:\n  facets no_gc, fuel',file=f)
        print(*calls[i:i+16],sep='\n',file=f)
        print('  return true',file=f)
print(len(calls),'Rust vectors', counts)
