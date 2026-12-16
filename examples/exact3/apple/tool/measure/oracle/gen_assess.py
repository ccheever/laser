from pathlib import Path
from cases import b
import json
def tests(path):
    code="""// Rust oracle fixtures rendered by oracle/gen_assess.py.
@export_abi
pub fn test_assess_invalid() -> bool:
	facets fuel
	var dst: FixedArray[u8,4]=fixed_new()
	dst[0]=135
	if at_measure_assess(limits: b"",products: b"",edit dst: dst.as_mut_slice())!= -4294967296: return false
	if at_measure_assess(limits: b"\\x01",products: b"",edit dst: dst.as_mut_slice())!= -4294967296: return false
	if at_measure_assess(limits: b"\\x00\\x01",products: b"",edit dst: dst.as_mut_slice())!= -4294967296: return false
	if at_measure_assess(limits: b"\\x00",products: b"x",edit dst: dst.as_mut_slice())!= -4294967296: return false
	if dst[0]!=135: return false
	if at_measure_assess(limits: b"\\x00",products: b"",edit dst: dst.as_mut_slice())!=4: return false
	return dst[0]==0
"""
    for i,line in enumerate(path.read_text().splitlines()):
        src,prod,res=json.loads(line)
        code+=f"""
@export_abi
pub fn test_product_{i}() -> bool:
	facets fuel
	let s={b(bytes(src))}
	let p={b(bytes(prod))}
	let expected={b(bytes(res))}
	var dst: FixedArray[u8,{len(res)}]=fixed_new()
	dst[0]=99
	if at_measure_assess(limits: s,products: p,edit dst: dst.as_mut_slice().take_mut({len(res)-1}))!= -{len(res)}: return false
	if dst[0]!=99: return false
	let n=at_measure_assess(limits: s,products: p,edit dst: dst.as_mut_slice())
	return n=={len(res)} and dst.as_slice().eq_at(0,expected)
"""
    return code+guards()

def guards():
    import struct
    def row(s):
        return struct.pack("<I1sQQI",1,s,16384,4096,0)
    return f"""
@export_abi
pub fn test_assess_index() -> bool:
	facets fuel
	let sorted={b(bytes(1)+row(b'a')+row(b'b')+row(b'c'))}
	let duplicate={b(bytes(1)+row(b'b')+row(b'b'))}
	let reversed={b(bytes(1)+row(b'b')+row(b'a'))}
	var rows: Arena[AtMeasureLimit]=arena_new(0)
	var dst: FixedArray[u8,4]=fixed_new()
	if at_measure_assess(limits: duplicate,products: b"",edit dst: dst.as_mut_slice())!= -4294967296: return false
	if at_measure_assess(limits: reversed,products: b"",edit dst: dst.as_mut_slice())!= -4294967296: return false
	if not at_measure_index(s: sorted,edit rows:): return false
	if at_measure_lookup(s: sorted,app: b"c",rows:)!=2: return false
	if at_measure_lookup(s: sorted,app: b"a",rows:)!=0: return false
	if at_measure_lookup(s: sorted,app: b"z",rows:)!=4294967295: return false
	var tiny: Arena[u8]=arena_new(36)
	return not at_measure_total_message(edit buf: tiny,app: b"a",field: 0,now: 3,limit: 2,next: 0,lower: false)
"""
