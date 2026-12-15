"""Exercise both private storage histories with all retained rows live."""
from index import rows,s
import json
from collections import Counter

traces=[]
for op,b in rows():
    if op==40:traces.append([])
    if 40<=op<=47:traces[-1].append(b)
tests=[t for t in traces if len(t)>250 and any(b[0]==47 for b in t)]
assert len(tests)==2
counts=Counter(b[0] for trace in tests for b in trace)
with (s/'retained.lsrk').open('w') as f:
    f.write((s/'packet-base.lsrk').read_text())
    for i,trace in enumerate(tests):
        data=''.join('\\x%02x'%x for x in b''.join(trace))
        f.write(f'''
pub fn test_ca_retained_{i}() -> bool:
	var heap: FixedArray[u64, 1048576]=fixed_new()
	var dst: FixedArray[u8, 4096]=fixed_new()
	return ca_replay(s: b"{data}", edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())==0
''')
(s/'retained.json').write_text(json.dumps(counts))
print('Private storage events',dict(counts))
