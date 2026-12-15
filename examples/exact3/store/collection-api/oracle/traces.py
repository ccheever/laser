from index import rows,s
from collections import Counter
import json

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

traces=[]
for op,b in rows():
    if not 40<=op<=53: continue
    if op in [40,50,53]: traces.append([])
    traces[-1].append(b)
body=(s/'packet-base.lsrk').read_text()
counts=Counter()
tests=[]
for trace in traces:
    # Private work counters at 1000/8000 rows run in the retained suite.
    if len(trace)>250 and any(b[0]==47 for b in trace):continue
    # The complete oversized history runs in the wide suite. The
    # scalar suite also exercises its prefix, counted only here.
    group=[]
    for b in trace:
        if len(b)>1048576: break
        counts[b[0]]+=1
        group.append(b)
    if group:tests.append(group)

with (s/'traces.lsrk').open('w') as f:
    f.write(body)
    for i,trace in enumerate(tests):
        words=262144 if len(trace)>4000 else 16384
        if trace[0][0]==40 and len(trace)<200:words=4096
        f.write(f'''
pub fn test_ca_trace_{i}() -> bool:
	var heap: FixedArray[u64, {words}]=fixed_new()
	var dst: FixedArray[u8, 4096]=fixed_new()
	return ca_replay(s: {literal(b"".join(trace))}, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())==0
''')
(s/'traces.json').write_text(json.dumps(counts))
print('Stateful events',dict(counts))
