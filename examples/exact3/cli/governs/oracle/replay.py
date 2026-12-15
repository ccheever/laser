import json
def lit(x):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in x)+'"'
def ordered(value):
    if isinstance(value,list): return [ordered(x) for x in value]
    if not isinstance(value,dict): return value
    for keys in [
      "documents problems","number file title stated stub governs supersedes superseded_by properties",
      "text line","id statement check status line","range message","file start end line column",
    ]:
        if set(keys.split())==set(value): return {k:ordered(value[k]) for k in keys.split()}
    return {k:ordered(v) for k,v in value.items()}
def wire(x): return lit(json.dumps(ordered(x),separators=(',',':'),ensure_ascii=False).encode())
def replay(rows):
    test="""
fn gv_compare(command: u32, s, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var t: FixedArray[u64,4096]=fixed_new()
	var b: FixedArray[u8,8192]=fixed_new()
	var dst: FixedArray[u8,8192]=fixed_new()
	let n=gv_step(command:, rc: 0, s:, edit t: t.as_mut_slice(), edit b: b.as_mut_slice(), edit dst: dst.as_mut_slice())
	return n==as_u64(expected.len) and dg_at(s: dst.as_slice(), i: 0, v: expected)
"""
    for j,(op,x,y) in enumerate(rows):
        if op=='scan':continue
        test+=f'\npub fn test_gv_case_{j}() -> bool:\n\tfacets no_gc, fuel\n'
        if op=='pattern':
            for i,expected in enumerate(y):
                test+=f'\tif gv_matches(a: {lit(x[0].encode())}, path: {lit(x[1].encode())}, op: {i})!={str(expected).lower()}: return false\n'
            test+='\treturn true\n'
        else:
            test+=f'\treturn gv_compare(command: {op}, s: {wire(x)}, expected: {wire(y)})\n'
    return test
