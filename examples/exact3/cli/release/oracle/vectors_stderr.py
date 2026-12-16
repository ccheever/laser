import json
from replay import lit

def source(oracle):
    return [json.loads(x) for x in (oracle/'stderr.jsonl').read_bytes().splitlines()]

def replay(oracle):
    items=['''fn xcli_test_tail(raw,expected: Slice[u8]) -> bool:
	facets fuel
	var tmp: FixedArray[u8,5400]=fixed_new()
	var d: FixedArray[u8,5400]=fixed_new()
	let n=xcli_android_stderr(raw:,edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice())
	return n==as_i64(expected.len) and d.as_slice().eq_at(0,expected)
''']
    for i,(raw,expected) in enumerate(source(oracle)):
        items.append(f"""pub fn test_builder_tail_{i}() -> bool:
	facets fuel
	return xcli_test_tail(raw: {lit(bytes(raw))},expected: {lit(expected.encode())})""")
    return '\n'.join(items)+'\n'

def wasm(oracle,w):
    (w/'stderr.json').write_text(json.dumps(source(oracle)))
