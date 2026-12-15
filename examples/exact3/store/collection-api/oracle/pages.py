from index import rows,s
import json,re,struct,sys
from collections import Counter

def literal(data):
    return 'b"'+re.sub('[^ -~]|["\\\\]',lambda m:'\\x%02x'%ord(m[0]),data.decode('latin1'))+'"'

body=(s/'collection.lsrk').read_text()
cases=[(op,b) for op,b in rows() if op in [32,61] and len(b)>8192 and b[5:9]==bytes(4) and len(b)>30000 and len(b)<300000 and op==61]
counts=Counter()
with (s/'pages.lsrk').open('w') as f:
    f.write(body)
    for i,(op,b) in enumerate(cases):
        if len(sys.argv)>1 and i>=int(sys.argv[1]):break
        n,e,m=struct.unpack('<III',b[1:13])
        assert e==0
        count=[128,256,1024][i]
        counts[32]+=1
        counts[61]+=1
        f.write(f'''
pub fn test_ca_page_{i}() -> bool:
	var heap: FixedArray[u64, {48*count+512}]=fixed_new()
	var dst: FixedArray[u8, {m}]=fixed_new()
	let x={literal(b[13:13+n])}
	let y={literal(b[13+n:])}
	if not ca_forward_case(x:, y:, e: 0, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice()): return false
	return ca_compare_case(op: 32, x:, y: y.tail(8), e: 0, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())
''')
(s/'pages.json').write_text(json.dumps(counts))
