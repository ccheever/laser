from index import rows,s
import json,re,struct

def literal(data):
    return 'b"'+re.sub('[^ -~]|["\\\\]',lambda m:'\\x%02x'%ord(m[0]),data.decode('latin1'))+'"'

body=(s/'collection.lsrk').read_text()
cases=[b for op,b in rows() if op==61 and b[5:9]==bytes(4) and 30000<len(b)<300000]
assert len(cases)==3
counted={b for op,b in rows() if op==32}
for name,op in [('pages',61),('counted',32)]:
    with (s/(name+'.lsrk')).open('w') as f:
        f.write(body)
        for i,b in enumerate(cases):
            n,e,m=struct.unpack('<III',b[1:13])
            assert struct.pack('<BIII',32,n,0,m-8)+b[13:13+n]+b[13+n+8:] in counted
            count=[128,256,1024][i]
            entry='ca_forward_case(x:, y:' if op==61 else 'ca_compare_case(op: 32, x:, y: y.tail(8)'
            f.write(f'''
pub fn test_ca_page_{i}() -> bool:
	var heap: FixedArray[u64, {48*count+512}]=fixed_new()
	var dst: FixedArray[u8, {m}]=fixed_new()
	let x={literal(b[13:13+n])}
	let y={literal(b[13+n:])}
	return {entry}, e: 0, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())
''')
    (s/(name+'.json')).write_text(json.dumps({op:len(cases)}))
