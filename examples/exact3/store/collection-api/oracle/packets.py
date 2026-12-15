from index import rows,s
import json
from collections import Counter

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

counts=Counter()
seen=set()
groups=[]
stream=bytearray()
for op,b in rows():
    if not 54<=op<=60 or b in seen or len(b)>8192: continue
    seen.add(b)
    if len(stream)+len(b)>8192 and stream:
        groups.append(bytes(stream))
        stream.clear()
    counts[op]+=1
    stream.extend(b)
if stream:groups.append(bytes(stream))
with (s/'packets.lsrk').open('w') as f:
    f.write((s/'packet-base.lsrk').read_text())
    for i,b in enumerate(groups):
        f.write(f'\npub fn test_ca_packet_{i}() -> bool:\n\treturn ca_vector_test({literal(b)})\n')
print('Packet and layout vectors',dict(counts))
(s/'packets.json').write_text(json.dumps(counts))
