from index import rows,s
from pathlib import Path
import json,re,struct

def literal(data):
    return 'b"'+re.sub('[^ -~]|["\\\\]',lambda m:'\\x%02x'%ord(m[0]),data.decode('latin1'))+'"'

body=(s/'collection.lsrk').read_text()
cases=[b for op,b in rows() if op==61 and b[5:9]==bytes(4) and 30000<len(b)<300000]
assert len(cases)==3
counted={b for op,b in rows() if op==32}
# Use small row buffers in the oracle for these complete snapshots.
# Production conversion and the wire writer run unmodified.
body+='\n'+Path('oracle/page_rows.lsrk').read_text()
for name,op,fn,result,call in [
    ('pages',61,'ca_forward_case','h[state+11]','y.tail(8)'),
    ('counted',32,'ca_source_case','as_u64(rows)','expected')]:
    start=body.index('var w=CaWriter(',body.index('fn '+fn+'('))
    end=body.index('\n\n',start)
    driver=body[:start]+f'return ca_page_rows(h:, rows: as_u32({result}), expected: {call})'+body[end:]
    with (s/(name+'.lsrk')).open('w') as f:
        f.write(driver)
        for i,b in enumerate(cases):
            n,e,m=struct.unpack('<III',b[1:13])
            assert struct.pack('<BIII',32,n,0,m-8)+b[13:13+n]+b[13+n+8:] in counted
            count=[128,256,1024][i]
            entry='ca_forward_case(x:, y:' if op==61 else 'ca_compare_case(op: 32, x:, y: y.tail(8)'
            f.write(f'''
pub fn test_ca_page_{i}() -> bool:
	var heap: FixedArray[u64, {48*count+512}]=fixed_new()
	var dst: FixedArray[u8, 1]=fixed_new()
	let x={literal(b[13:13+n])}
	let y={literal(b[13+n:])}
	return {entry}, e: 0, edit h: heap.as_mut_slice(), edit dst: dst.as_mut_slice())
''')
    (s/(name+'.json')).write_text(json.dumps({op:len(cases)}))
