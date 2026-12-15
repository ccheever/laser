from index import rows,s
from collections import Counter
import json,struct

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

traces=[]
for op,b in rows():
    if not 40<=op<=53: continue
    if op in [40,50,53]: traces.append([])
    traces[-1].append(b)
body=(s/'packet-base.lsrk').read_text()
fn=body[body.index('fn ca_replay('):body.index('fn ca_vector_test')]
fn=fn[:fn.index('var map=')]+fn[fn.index('while at<s.len:'):]
fn=fn.replace('fn ca_replay(', 'fn ca_chunk(edit map: CaMap, edit o: CaOrigin, edit rows: CaMap, edit positions: CaMap, ')
body=body.replace('if op>=40 and op<=47:', '''if op==48:
			if not ca_restore(edit h:, edit o:, edit rows:, x: inputs.take(n)): return count
			at=at+13+n+m
			continue
		if op>=40 and op<=47:''')
counts=Counter()
tests=[]
for trace in traces:
    # Private work counters at 1000/8000 rows are run by the native ABI.
    if len(trace)>250 and any(b[0]==47 for b in trace):continue
    group=[]
    size=0
    for b in trace:
        op,n,e,m=struct.unpack('<BIII',b[:13])
        if len(b)>1048576:
            # The next operation is a full window. Do not elide the
            # oversized request in the middle of a stateful replay.
            if group:tests.append(group)
            group=[]
            break
        counts[op]+=1
        group.append(b)
        size+=len(b)
        if len(trace)>4000 and size>4096 and op==44 and e==0:
            assert b[13:13+n]==bytes([0,0,0,0,0,64])
            tests.append(group)
            group=[trace[0],struct.pack('<BIII',48,m,0,0)+b[-m:]]
            size=0
    if group:tests.append(group)
from pathlib import Path
with (s/'traces.lsrk').open('w') as f:
    f.write(body+'\n'+Path('oracle/checkpoint.lsrk').read_text()+'\n'+fn)
    for i,trace in enumerate(tests):
        chunks=[bytearray()]
        for b in trace:
            if len(chunks[-1])+len(b)>4096 and chunks[-1]:chunks.append(bytearray())
            chunks[-1].extend(b)
        if trace[0][0]==40:
            name='ca_vector_test'
            if len(chunks)<=2:
                f.write(f'\npub fn test_ca_trace_{i}() -> bool:\n\treturn {name}({literal(b"".join(trace))})\n')
                continue
        words=16384 if trace[0][0]>=50 else 4096
        f.write(f'''
pub fn test_ca_trace_{i}() -> bool:
	var heap: FixedArray[u64, {words}]=fixed_new()
	var dst: FixedArray[u8, 4096]=fixed_new()
	var map=ca_map(bytes: false)
	var o=ca_origin()
	var rows=ca_map(bytes: true)
	var positions=ca_map(bytes: true)
''')
        for chunk in chunks:
            f.write(f'\tif ca_chunk(edit map:, edit o:, edit rows:, edit positions:, s: {literal(chunk)}, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false\n')
        f.write('\treturn true\n')
(s/'traces.json').write_text(json.dumps(counts))
print('Stateful events',dict(counts))
