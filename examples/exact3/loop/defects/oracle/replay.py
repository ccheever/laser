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
    for i,(tag,*v) in enumerate(lines('calls')):
        header=f"pub fn test_lo_defects_{tag}_{i}() -> bool:\n"
        if tag=="shape":
            rows,errors=v
            words=[]
            text=bytearray()
            for row in rows:
                for s in row:
                    if s is None:
                        words.append(2**64-1)
                    else:
                        words.append((len(text)<<32)|len(s.encode()))
                        text.extend(s.encode())
            need=''.join(errors).encode()
            checks=[]
            end=0
            for j,e in enumerate(errors,1):
                end+=len(e.encode())
                checks.append(f'\tif ends[{j}]!={end}: return false\n')
            raw=b''.join(x.to_bytes(8,'little') for x in words)
            yield header+f'''	let raw={b(raw)}
	var rows: FixedArray[u64,{len(words)}]=fixed_new()
	for i in 0..<{len(words)}:
		rows[i]=raw.read_u64_le(i*8)
	var ends: FixedArray[u64,{1+3*len(rows)}]=fixed_new()
	var dst: FixedArray[u8,{max(1,len(need))}]=fixed_new()
	let n=lo_defects_shape(rows:rows.as_slice(),text:{b(text)},edit ends:ends.as_mut_slice(),edit dst:dst.as_mut_slice())
	if n!={len(need)} or ends[0]!={len(errors)}: return false
{''.join(checks)}	return dst.as_slice().eq_at(0,{b(need)})
'''
        if tag=="witness":
            data,prefix,expect,line=v
            ret='return pos==0xffffffffffffffff'
            if line is not None:
                ret=f'return as_u32(pos)=={len(line.encode())} and data.eq_at(as_u32(pos>>32),{b(line)})'
            yield header+f'''	let data={b(data)}
	let pos=lo_defects_witness(data:,prefix:{b(prefix)},expect:{b(expect)})
	{ret}
'''
        if tag=="judge":
            seed,expect,check,failure,interrupt,unavailable,(status,reason)=v
            flags=(failure is not None)+2*interrupt+4*(unavailable is not None)+8*(check is not None)
            id=['qualified','refused','interrupted','unavailable'].index(status)+4
            reason=reason or ''
            n=len(reason.encode())
            yield header+f'''	var info: FixedArray[u64,2]=fixed_new()
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	let status=lo_defects_judge(seed:{b(seed)},expect:{b(expect)},prefix:{b('seed refused: '+seed+' :: ')},data:{b(check or [])},failure:{b(failure or '')},flags:{flags},edit info:info.as_mut_slice(),edit dst:dst.as_mut_slice())
	return status=={id} and info[1]=={n} and dst.as_slice().eq_at(0,{b(reason)})
'''
        if tag=="classify":
            phase,log,flags,code,unavailable,status,reason=v
            n=len((reason or '').encode())
            yield header+f'''	var size:FixedArray[u64,1]=fixed_new()
	var dst:FixedArray[u8,{max(1,n)}]=fixed_new()
	let status=lo_defects_classify(phase:{b(phase)},log:{b(log)},flags:{flags},code:{code or 0},unavailable:{unavailable or 0},edit size:size.as_mut_slice(),edit dst:dst.as_mut_slice())
	return status=={status} and size[0]=={n} and dst.as_slice().eq_at(0,{b(reason or '')})
'''
    yield '''pub fn test_lo_defects_short_loan() -> bool:
	var dst:FixedArray[u8,7]=fixed_new()
	let n=lo_defects_quote(edit dst:dst.as_mut_slice(),pos:0,s:b"\\x01x")
	if n!=8 or dst[6]!=120: return false
	if lo_defects_quote(edit dst:dst.as_mut_slice(),pos:0,s:b"\\x01xy")!=9: return false
	if lo_defects_literal(code:0,edit dst:dst.as_mut_slice())!=20: return false
	if lo_defects_literal(code:1,edit dst:dst.as_mut_slice())!=52: return false
	var info:FixedArray[u64,2]=fixed_new()
	if lo_defects_judge(seed:b"s",expect:b"",prefix:b"",data:b"",failure:b"e",flags:15,edit info:info.as_mut_slice(),edit dst:dst.as_mut_slice())!=6: return false
	if lo_defects_classify(phase:b"check",log:b"",flags:48,code:7,unavailable:77,edit size:info.as_mut_slice(),edit dst:dst.as_mut_slice())!=17: return false
	return lo_defects_hex(digest:b"01234567890123456789012345678901",edit dst:dst.as_mut_slice())==64
'''
