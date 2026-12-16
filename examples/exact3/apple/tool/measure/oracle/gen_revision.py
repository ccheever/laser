import json
from cases import b
def tests(path):
    out="""// Rust device recording samples from oracle/revision_compare.rs.
@export_abi
pub fn test_measure_refresh() -> bool:
	facets fuel
	if at_measure_retry_width(0) or at_measure_retry_width(-4294967296): return false
	if not at_measure_retry_width(-1) or not at_measure_retry_width(-4294967295): return false
	var a: FixedArray[u32,256]=fixed_new()
	var f: FixedArray[u32,256]=fixed_new()
	var dst: FixedArray[u8,512]=fixed_new()
	if at_measure_add(s: b"[bad",after: b"a",app: b"b",row: b"[b]",edit old: a.as_mut_slice(),edit fresh: f.as_mut_slice(),edit dst: dst.as_mut_slice())!=5: return false
	if dst[0]!=4: return false
	if at_measure_add(s: b"[a]",after: b"a",app: b"a",row: b"[b",edit old: a.as_mut_slice(),edit fresh: f.as_mut_slice(),edit dst: dst.as_mut_slice())!=5: return false
	return dst[0]==4

@export_abi
pub fn test_measure_growth() -> bool:
	var d: FixedArray[u64,1]=fixed_new()
	d[0]=123
	if at_measure_next_capacity(now: 0)!=256 or at_measure_next_capacity(now: 255)!=256: return false
	if at_measure_next_capacity(now: 256)!=512 or at_measure_next_capacity(now: 2147483647)!=4294967294: return false
	if at_measure_next_capacity(now: 2147483648)!=4294967295 or at_measure_next_capacity(now: 4294967295)!=4294967295: return false
	if at_measure_round_checked(bytes: 9,step: 0,checked: false,edit dst: d.as_mut_slice())!=1: return false
	if at_measure_round_checked(bytes: 9,step: 2,checked: false,edit dst: d.as_mut_slice().take_mut(0))!=3: return false
	if at_measure_round_checked(bytes: 18446744073709551615,step: 2,checked: true,edit dst: d.as_mut_slice())!=2 or d[0]!=123: return false
	if at_measure_round_checked(bytes: 18446744073709551615,step: 2,checked: false,edit dst: d.as_mut_slice())!=0 or d[0]!=0: return false
	return at_measure_round_checked(bytes: 1,step: 2,checked: true,edit dst: d.as_mut_slice())==0 and d[0]==2
"""
    for i,line in enumerate(path.read_text().splitlines()):
        s,prev,app,data,n,tag,answer=json.loads(line)
        args=f"s: {b(s)},after: {b(prev)},app: {b(app)},measured: {b(bytes(data))},executable: {n},bundle: {n},"
        out+=f"""
@export_abi
pub fn test_revision_{i}() -> bool:
	facets fuel
	var a: FixedArray[u32,512]=fixed_new()
	var f: FixedArray[u32,512]=fixed_new()
	var buf: FixedArray[u8,1024]=fixed_new()
	buf[0]=77
	if at_measure_revise({args}edit old: a.as_mut_slice().take_mut(0),edit fresh: f.as_mut_slice(),edit dst: buf.as_mut_slice())!= -4294967297: return false
	let need=at_measure_revise({args}edit old: a.as_mut_slice(),edit fresh: f.as_mut_slice(),edit dst: buf.as_mut_slice().take_mut(1))
	if need>=0 or buf[0]!=77: return false
	let n=at_measure_revise({args}edit old: a.as_mut_slice(),edit fresh: f.as_mut_slice(),edit dst: buf.as_mut_slice())
	if n!=0-need or n<5 or buf[0]!={tag}: return false
	let start=5+buf.as_slice().read_u32_le(1)
	return start+{len(answer)}==as_u32(n) and buf.as_slice().eq_at(start,{b(answer)})
"""
    return out
