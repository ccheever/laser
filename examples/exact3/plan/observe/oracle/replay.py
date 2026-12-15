def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def replay(lines):
    for i,row in enumerate(lines):
        op,*args=row.split(' ')
        if op=='quote':
            a,b=args
            yield f"""pub fn test_obs_{i}() -> bool:
	var dst: FixedArray[u8, 256]=fixed_new()
	let n=obs_quote(s: {lit(a)}, edit dst: dst.as_mut_slice())
	if n!={len(b)//2}: return false
	return dst.as_slice().eq_at(0,{lit(b)})
"""
