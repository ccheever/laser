from index import rows,s
import json,re,struct
from collections import Counter

def literal(data):
    def escape(m):return '\\x%02x'%m.group()[0]
    return 'b"'+re.sub('[^ -~]|["\\\\]',lambda m:'\\x%02x'%ord(m[0]),data.decode('latin1'))+'"'

body=(s/'collection.lsrk').read_text()
cases=[(op,b) for op,b in rows() if op in [32,61] and len(b)>1100000]
assert len(cases)==3
big=next(b for op,b in cases if op==61)
again=next(b for op,b in cases if op==32 and len(b)>10000000)
wide=next(b for op,b in cases if op==32 and len(b)<=10000000)
n,e,m=struct.unpack('<III',big[1:13])
assert again[13:13+n]==big[13:13+n] and again[13+n:]==big[13+n+8:]
with (s/'oversize.lsrk').open('w') as f:
    f.write(body)
    f.write(f'''
pub fn test_ca_wide_projection() -> bool:
	return ca_vector_test({literal(wide)})

pub fn test_ca_stop_after_duplicate() -> bool:
	var heap: FixedArray[u64, 4096]=fixed_new()
	var dst: FixedArray[u8, 4096]=fixed_new()
	let x={literal(big[13:13+n])}
	let y={literal(big[13+n:])}
	if not ca_forward_case(x:, y:, e: {e}, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice()): return false
	return ca_compare_case(op: 32, x:, y: y.tail(8), e: {e}, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())
''')
(s/'oversize.json').write_text(json.dumps(Counter(op for op,b in cases)))
