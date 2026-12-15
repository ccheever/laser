from replay import lit
from struct import unpack_from

def cases(oracle):
    raw=(oracle/'rows.bin').read_bytes()
    i=0
    while i<len(raw):
        dry,n=unpack_from('<2I',raw,i)
        i+=8
        data=raw[i:i+n]
        i+=n
        size=unpack_from('<I',raw,i)[0]
        i+=4
        yield bool(dry),data,raw[i:i+size]
        i+=size
    assert i==len(raw)

def replay(oracle):
    tests=['''fn xcli_f_test(g: Slice[u8], dry: bool, want: Slice[u8]) -> bool:
	facets fuel
	var work: FixedArray[u32, 128]=fixed_new()
	var dst: FixedArray[u8, 16384]=fixed_new()
	let n=xcli_fix_rows(g:, dry:, query: 0, edit work: work.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
''']
    for i,(dry,data,want) in enumerate(cases(oracle)):
        tests.append(f'pub fn test_xcli_fix_{i}() -> bool:\n\tfacets fuel\n\treturn xcli_f_test(g: {lit(data)}, dry: {str(dry).lower()}, want: {lit(want)})')
    return '\n'.join(tests)+'\n'
