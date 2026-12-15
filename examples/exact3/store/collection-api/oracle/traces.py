from index import rows,s
from collections import Counter
import json

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

traces=[]
for op,b in rows():
    if not 40<=op<=54: continue
    if op in [40,50,53,54]: traces.append([])
    traces[-1].append(b)
body=(s/'collection.lsrk').read_text()
fn=body[body.index('fn ca_replay('):body.index('fn ca_vector_test')]
fn=fn[:fn.index('var map=')]+fn[fn.index('while at<s.len:'):]
fn=fn.replace('fn ca_replay(', 'fn ca_chunk(edit map: CaMap, edit o: CaOrigin, edit rows: CaMap, edit positions: CaMap, ')
counts=Counter()
with (s/'traces.lsrk').open('w') as f:
    f.write(body+'\n'+fn)
    for i,trace in enumerate(traces):
        if any(len(b)>100000 for b in trace) or trace[0][0]==54: continue
        chunks=[bytearray()]
        for b in trace:
            if len(chunks[-1])+len(b)>8192 and chunks[-1]:chunks.append(bytearray())
            counts[b[0]]+=1
            chunks[-1].extend(b)
        words=131072 if len(trace)>500 else 16384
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
