from pathlib import Path
def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def replay(lines):
    yield open('oracle/test.lsrk').read()
    yield open("oracle/rows.lsrk").read()
    for i,row in enumerate(lines):
        op,*args=row.split(' ')
        if op=='string':
            limit,s,code,used,parts=args
            if parts==".": parts=""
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
        elif op=='probe':
            yield f"""pub fn test_http_example_{i}() -> bool:
	var state: FixedArray[u32,13]=fixed_new()
	var text: FixedArray[u8,32]=fixed_new()
	for j in 0..<5:
		if http_probe(reply: 1, edit state: state.as_mut_slice(), edit text: text.as_mut_slice())!=10+j: return false
	let status=http_probe(reply: 1, edit state: state.as_mut_slice(), edit text: text.as_mut_slice())
	if status!={args[0]}+1: return false
	if state[1]!=1 or state[2]!=0 or state[3]!=1 or state[4]!=1 or state[5]!=0: return false
	if state[6]!=5 or state[7]!=64 or state[8]!=0 or state[9]!=0: return false
	if state[10]!=4 or state[11]!=22 or state[12]!=64: return false
	return text.as_slice().eq_at(0,b"name[{{\\"name\\":\\"hello\\"}}]")
"""
        elif op=='array':
            s,m,status,nxt,data=args
            yield f"""pub fn test_http_array_{i}() -> bool:
	return http_array_trial(s: {lit(s)}, maximum: {m}, status: {status}, next: {nxt}, expected: {lit(data)})
"""
        elif op=='word':
            s,word,status,nxt=args
            yield f"""pub fn test_http_word_{i}() -> bool:
	return http_word_trial(s: {lit(s)}, word: {lit(word)}, status: {status}, next: {nxt})
"""
    for path in sorted(Path('oracle').glob('*_test.lsrk')):
        yield path.read_text()
