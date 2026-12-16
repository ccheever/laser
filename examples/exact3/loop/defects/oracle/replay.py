import json
from pathlib import Path

def b(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s)+'"'

def lines(file):
    return [json.loads(x) for x in Path('oracle',file+'.jsonl').read_text().split('\n') if x]

def tests():
    for i,(u,s,e,r,a,m,p) in enumerate(lines('rows')):
        code=0 if m is None else 1 if m.startswith('active') else 2
        id=4294967295 if r is None else i
        n=len(p.encode())
        yield f'''pub fn test_lo_defects_row_{i}() -> bool:
	if lo_defects_active({id})!={str(a).lower()}: return false
	if lo_defects_misshapen(unit_name: {b(u)}, seed: {b(s)}, expect: {b(e)}, awaited: {id}, reason: {b(r or "")})!={code}: return false
	var dst: FixedArray[u8,{n}]=fixed_new()
	if lo_defects_prefix(seed: {b(s)}, edit dst: dst.as_mut_slice())!={n}: return false
	return dst.as_slice().eq_at(0,{b(p)})
'''
    yield '''pub fn test_lo_defects_row_refusals() -> bool:
	var dst: FixedArray[u8,18]=fixed_new()
	if lo_defects_prefix(seed:b"x",edit dst:dst.as_mut_slice())!=19 or dst[0]!=0: return false
	if lo_defects_prefix(seed:b"\\xff",edit dst:dst.as_mut_slice())!=0xffffffffffffffff: return false
	if lo_defects_misshapen(unit_name:b"\\xff",seed:b"",expect:b"",awaited:0,reason:b"")!=3: return false
	if lo_defects_misshapen(unit_name:b"",seed:b"\\xff",expect:b"",awaited:0,reason:b"")!=3: return false
	if lo_defects_misshapen(unit_name:b"",seed:b"",expect:b"\\xff",awaited:0,reason:b"")!=3: return false
	return lo_defects_misshapen(unit_name:b"",seed:b"",expect:b"",awaited:0,reason:b"\\xff")==3
'''
