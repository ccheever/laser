def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def replay(lines):
    yield open('oracle/test.lsrk').read()
    yield open("oracle/rows.lsrk").read()
    for i,row in enumerate(lines):
        op,*args=row.split(' ')
        if op=='string':
            limit,s,code,used,parts=args
            yield f"""pub fn test_http_{i}() -> bool:
	return http_trial(s: {lit(s)}, limit: {limit}, code: {code}, used: {used}, parts: {lit(parts)})
"""
        elif op=='number':
            k,s,code,bits=args
            yield f"""pub fn test_http_{i}() -> bool:
	return http_numeric(s: {lit(s)}, kind: {k}, code: {code}, bits: {bits})
"""
        elif op=='match':
            old,slots,keys,budget,status,used,edits=args
            yield f"""pub fn test_http_match_{i}() -> bool:
	return http_match_trial(old: {lit(old)}, packed: {lit(slots)}, keys: {lit(keys)}, budget: {budget}, status: {status}, used: {used}, edits: {lit(edits)})
"""
        elif op=='skip':
            base,s,status,nxt=args
            yield f"""pub fn test_http_skip_{i}() -> bool:
	return http_skip_trial(s: {lit(s)}, base: {base}, status: {status}, next: {nxt})
"""
