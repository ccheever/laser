"""Replay the private stock constructors' arguments and tagged bytes."""
def replay(lines, literal):
    tests = []
    for line in lines:
        if not line.startswith("fragment "):
            continue
        _, code, name, a, b, text, wire, words = line.split()
        pairs = words.split(',')
        n = len(pairs) // 2
        compare = ' and '.join(f'pairs[{i}]=={v}' for i,v in enumerate(pairs))
        size = len(text + wire) // 2
        args = f'code: {code}, id: 17, name: {literal(name)}, a: {a}, b: {b}, text: {literal(text)}'
        tests.append(f'''pub fn test_gc_content_fragment_{code}() -> bool:
	var buf: FixedArray[u8, {size}]=fixed_new()
	var pairs: FixedArray[u64, 8]=fixed_new()
	pairs[0]=42
	if gc_content_fragment({args}, edit storage: buf.as_mut_slice(), edit pairs: pairs.as_mut_slice().take_mut(7))!=0: return false
	if gc_content_fragment({args}, edit storage: buf.as_mut_slice().take_mut({size-1}), edit pairs: pairs.as_mut_slice())!=0: return false
	if pairs[0]!=42: return false
	if gc_content_fragment({args}, edit storage: buf.as_mut_slice(), edit pairs: pairs.as_mut_slice())!={n}: return false
	return buf.as_slice().eq_at(0,{literal(text+wire)}) and {compare}
''')
    tests.append('''pub fn test_gc_content_fragment_bounds() -> bool:
	var buf: FixedArray[u8, 64]=fixed_new()
	var pairs: FixedArray[u64, 8]=fixed_new()
	for code in 489..<501:
		let n=gc_content_fragment(code:, id: 0, name: b"", a: 0, b: 0, text: b"", edit storage: buf.as_mut_slice(), edit pairs: pairs.as_mut_slice())
		if (n==0)!=(code==489 or code==500): return false
	if gc_content_fragment(code: 490, id: 0, name: b"\\xff", a: 0, b: 0, text: b"", edit storage: buf.as_mut_slice(), edit pairs: pairs.as_mut_slice())!=0: return false
	return gc_content_fragment(code: 490, id: 0, name: b"", a: 0, b: 0, text: b"\\xff", edit storage: buf.as_mut_slice(), edit pairs: pairs.as_mut_slice())==0
''')
    return tests
