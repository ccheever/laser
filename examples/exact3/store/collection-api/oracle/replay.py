"""Generate K test entries. Keep related requests in a single stateful invocation."""
from index import s,rows
from pathlib import Path
import os,json,hashlib
from collections import Counter

def join(parts):
    return '\n'.join(Path(p).read_text() for p in parts)
parts=Path("oracle/order").read_text().split()
extra=["oracle/ordered.lsrk","oracle/origin.lsrk","oracle/apart.lsrk","oracle/packets.lsrk"]
driver=Path('oracle/replay.lsrk').read_text()
body=join(parts+extra)+'\n'+driver
(s/'collection.lsrk').write_text(body)

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

# These stateless vectors do not call the map or origin modules.
base=join(parts[:parts.index("ordered.lsrk")])+'\n'
base+=driver[:driver.index('\tvar map=')]+driver[driver.index('\twhile at<s.len:'):driver.index('\t\tif op>=40')]
base+='\t\tif not ca_compare_case'+driver.split('if not ca_compare_case')[1].split('fn ca_wide_test')[0]
counts=Counter()
seen=set()
groups=[]
stream=bytearray()
for op,data in rows():
    if op>32 or data in seen or len(data)>8192:continue
    seen.add(data)
    if len(stream)+len(data)>8192 and stream:
        groups.append(bytes(stream))
        stream.clear()
    counts[op]+=1
    stream.extend(data)
if stream:groups.append(bytes(stream))
with (s/'replay.lsrk').open('w') as f:
    f.write(base)
    for i,group in enumerate(groups):
        f.write(f'\npub fn test_ca_vectors_{i}() -> bool:\n\treturn ca_vector_test({literal(group)})\n')
print('Distinct vectors',dict(counts),flush=True)
(s/'replay.json').write_text(json.dumps(counts))
