from pathlib import Path


def literal(data):
    return 'b"' + ''.join(f'\\x{b:02x}' for b in data) + '"'


def tests():
    yield '''
fn mac_name_case(s, expected: Slice[u8]) -> bool:
	facets fuel
	var buf: FixedArray[u8, 256]=fixed_new()
	let n=mac_executable(name: s, edit dst: buf.as_mut_slice().take_mut(expected.len))
	if n!=as_i64(expected.len): return false
	if not buf.as_slice().eq_at(0,expected): return false
	let short=mac_executable(name: s, edit dst: buf.as_mut_slice().take_mut(expected.len-1))
	return short==n

pub fn test_mac_invalid_utf8() -> bool:
	facets fuel
	var buf: FixedArray[u8, 8]=fixed_new()
	return mac_executable(name: b"\\xff", edit dst: buf.as_mut_slice()) == -1
'''
    for i, line in enumerate(Path('oracle/names.tsv').read_text().splitlines()):
        s, expected = (bytes.fromhex(v) for v in line.split('\t'))
        yield f'''pub fn test_mac_name_{i}() -> bool:
	facets fuel
	return mac_name_case(s: {literal(s)}, expected: {literal(expected)})
'''
