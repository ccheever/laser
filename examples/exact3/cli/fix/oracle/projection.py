"""Encode the Rust result values from rows.bin as foreign constructor calls."""
import json
from struct import unpack_from
from vectors import cases
from order import words, string
from replay import lit


def events(value):
    if isinstance(value, dict):
        return words(3) + b''.join(words(5)+string(k)+events(v) for k,v in value.items()) + words(4)
    if isinstance(value, list):
        return words(1) + b''.join(map(events, value)) + words(2)
    if isinstance(value, str):
        return words(6) + string(value)
    if value is None:
        return words(7)
    if isinstance(value, bool):
        return words(8 if value else 12)
    return words(9, value)


def data(oracle):
    for _,_,packet in cases(oracle):
        counts=unpack_from('<5I',packet)
        at=20+4*(sum(counts))
        size=unpack_from('<I',packet,at)[0]
        src=packet[at+4:at+4+size]
        yield packet[:at],src,events(json.loads(src))
    for src in (b'{"x":"\\u0000\\t\\n\\uD83D\\uDC37"}', b'4294967295', b'""'):
        yield b'',src,events(json.loads(src))


def replay(oracle):
    tests=['''fn xcli_projection_test(src,want: Slice[u8]) -> bool:
	facets fuel
	var dst: FixedArray[u8,32768]=fixed_new()
	if xcli_fix_value(src:,edit dst: dst.as_mut_slice().take_mut(want.len-1))!= -1: return false
	let n=xcli_fix_value(src:,edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
''']
    for i,(_,src,want) in enumerate(data(oracle)):
        assert 0<len(want)<=32768
        tests.append(f'''pub fn test_xcli_projection_{i}() -> bool:
	facets fuel
	return xcli_projection_test(src: {lit(src)},want: {lit(want)})''')
    return '\n'.join(tests)+'\n'
