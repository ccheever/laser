import json

def cases(literal):
    body=['''fn lo_trace_fixture(s, expect, digest:Slice[u8], ok:bool) -> bool:
	facets no_gc, fuel
	var text:FixedArray[u8,512]=fixed_new()
	var words:FixedArray[u64,256]=fixed_new()
	var dst:FixedArray[u8,1024]=fixed_new()
	var hash:FixedArray[u8,64]=fixed_new()
	let n=lo_trace_parse(s:, edit w:words.as_mut_slice(), edit text:text.as_mut_slice(), edit err:dst.as_mut_slice())
	if not ok: return n== -2-as_i64(expect.len) and dst.as_slice().eq_at(0,expect)
	if digest.len==0: return n==0
	if n!=1: return false
	let size=lo_trace_pretty(w:words.as_slice(),text:text.as_slice(),edit dst:dst.as_mut_slice())
	if size!=expect.len or not dst.as_slice().eq_at(0,expect): return false
	if lo_trace_recording(w:words.as_slice(),text:text.as_slice(),edit scratch:dst.as_mut_slice(),edit dst:hash.as_mut_slice())!=64: return false
	return hash.as_slice().eq_at(0,digest)
''']
    with open('oracle/parse.jsonl') as f:
        for i, line in enumerate(f):
            s,r=json.loads(line)
            ok='Ok' in r
            if ok:
                pretty, hashes=r['Ok']
                expected=pretty[2:-2] if hashes else ''
                digest=''.join(hashes)
            else:
                expected=r['Err']
                digest=''
            body.append(f'pub fn test_lo_trace_decode_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn lo_trace_fixture(s:{literal(s)},expect:{literal(expected)},digest:{literal(digest)},ok:{str(ok).lower()})')
    return body
