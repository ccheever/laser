"""Replay every input of the private scale driver in independent batches.

The unpartitioned trace (all 1,000 / 8,000 rows) is also checked with
both public ABIs. These small Pilot witnesses are not size measurements.
"""
from index import rows,s
import struct,json
from collections import Counter

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def recovered(head):
    assert len(head)==25
    return struct.pack('<BIII',46,len(head),0,0)+head

traces=[]
for op,b in rows():
    if op==40:traces.append([])
    if 40<=op<=47:traces[-1].append(b)
counts=Counter()
tests=[]
for trace in traces:
    if len(trace)<250 or not any(b[0]==47 for b in trace):continue
    counts.update(b[0] for b in trace)
    prefix=trace[:2]
    assert [b[0] for b in prefix]==[40,42]
    i=2
    batches=[]
    while trace[i+1][5:9]==struct.pack('<I',42):
        assert trace[i][0]==43 and trace[i+1][0]==47 and trace[i][5:9]==bytes(4)
        batches.append(trace[i]+trace[i+1])
        i+=2
    # Each setup edit adds eight new, ascending, disjoint primary keys.
    # Start each fragment at the previous Rust head, in an empty range.
    def start(at):
        return b''.join(prefix)+(recovered(trace[2*at][-25:]) if at else b'')
    for j in range(0,len(batches),2):
        tests.append(start(j)+b''.join(batches[j:j+2]))
    # The only nonempty seeks read three rows on either side of the
    # middle key. Retain the three batches that bracket that key.
    mid=len(batches)//2
    assert len(batches) in [125,1000]
    tests.append(start(mid-1)+b''.join(batches[mid-1:mid+2])+recovered(trace[i-2][-25:])+b''.join(trace[i:]))

with (s/'retained.lsrk').open('w') as f:
    f.write((s/'packet-base.lsrk').read_text())
    f.write('''
fn ca_fragment(s: Slice[u8]) -> bool:
	var heap: FixedArray[u64, 2304]=fixed_new()
	var dst: FixedArray[u8, 512]=fixed_new()
	return ca_replay(s:, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())==0
''')
    for i,b in enumerate(tests):
        fn="ca_fragment" if len(b)<1200 else "ca_vector_test"
        f.write(f'\npub fn test_ca_retained_{i}() -> bool:\n\treturn {fn}({literal(b)})\n')
(s/'retained.json').write_text(json.dumps(counts))
print('Private storage events',dict(counts))
