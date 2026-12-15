from index import rows,s
import json,re
from collections import Counter

def literal(data):
    return 'b"'+re.sub('[^ -~]|["\\\\]',lambda m:'\\x%02x'%ord(m[0]),data.decode('latin1'))+'"'

traces=[]
for op,b in rows():
    if op==40:traces.append([])
    if 40<=op<=47:traces[-1].append(b)
trace,= [t for t in traces if any(len(b)>1048576 for b in t)]
index=next(i for i,b in enumerate(trace) if len(b)>1048576)
body=(s/'wide.lsrk').read_text()
fn=body[body.index('fn ca_replay('):body.index('fn ca_vector_test')]
fn=fn[:fn.index('var map=')]+fn[fn.index('while at<s.len:'):]
fn=fn.replace('fn ca_replay(', 'fn ca_chunk(edit map: CaMap, edit o: CaOrigin, edit rows: CaMap, edit positions: CaMap, ')
with (s/'limit.lsrk').open('w') as f:
    f.write(body+'\n'+fn)
    f.write(f'''
pub fn test_ca_full_batch_refusal() -> bool:
	var heap: FixedArray[u64, 4096]=fixed_new()
	var dst: FixedArray[u8, 4096]=fixed_new()
	var map=ca_map(bytes: false)
	var o=ca_origin()
	var rows=ca_map(bytes: true)
	var positions=ca_map(bytes: true)
	if ca_chunk(edit map:, edit o:, edit rows:, edit positions:, s: {literal(b"".join(trace[:index]))}, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	var expanded: FixedArray[u64, 528384]=fixed_new()
	let n=as_u32(heap[0])
	for j in 0..<n: expanded[j]=heap[j]
	if ca_chunk(edit map:, edit o:, edit rows:, edit positions:, s: {literal(trace[index])}, edit h: expanded.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	if expanded[0]!=heap[0]: return false
	for i in 0..<n: heap[i]=expanded[i]
	return ca_chunk(edit map:, edit o:, edit rows:, edit positions:, s: {literal(b"".join(trace[index+1:]))}, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())==0
''')
(s/'limit.json').write_text(json.dumps(Counter(b[0] for b in trace[index:])))
