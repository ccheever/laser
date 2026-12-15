from index import s,rows
from pathlib import Path
import os,json
parts=Path("oracle/order").read_text().split()+["oracle/ordered.lsrk","oracle/replay.lsrk"]
body='\n'.join(Path(p).read_text() for p in parts)
(s/'collection.lsrk').write_text(body)
ops=set([1,2,3,4,6,7,8,*range(11,33)])
seen=set()
groups=[]
stream=bytearray()
counts={}
for op,data in rows():
    if op not in ops or data in seen or len(data)>8192:continue
    seen.add(data)
    if len(stream)+len(data)>8192 and stream:
        groups.append(bytes(stream))
        stream.clear()
    counts[op]=counts.get(op,0)+1
    stream.extend(data)
if stream:groups.append(bytes(stream))
with (s/'replay.lsrk').open('w') as f:
    f.write(body)
    for i,group in enumerate(groups):
        literal=''.join('\\x%02x'%x for x in group)
        f.write(f'\npub fn test_ca_vectors_{i}() -> bool:\n\treturn ca_vector_test(b"{literal}")\n')
print('Distinct vectors',counts,flush=True)
(s/'replay.json').write_text(json.dumps(counts))
