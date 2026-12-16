from replay import lit
from struct import unpack_from
import json

def table(oracle):
    raw=(oracle.parents[1]/'oracle/grammar.bin').read_bytes()
    offset=unpack_from('<I',raw,4)[0]
    n=unpack_from('<I',raw,offset)[0]
    return unpack_from(f'<{n}I',raw,offset+4)

def inputs(oracle):
    rows=table(oracle)
    expected=(oracle/'input.jsonl').read_bytes().splitlines()
    assert len(rows)==len(expected)
    tests=[]
    for i,(row,want) in enumerate(zip(rows,expected)):
        tests.extend([f'pub fn test_xcli_input_{i}() -> bool:',
            '\tfacets fuel',
            f'\tvar buf: FixedArray[u8, {len(want)}]=fixed_new()',
            f'\tif xcli_input(g: XCLI_GRAMMAR, row: {row}, edit dst: buf.as_mut_slice().take_mut({len(want)-1}))!=-1: return false',
            f'\tif xcli_input(g: XCLI_GRAMMAR, row: {row}, edit dst: buf.as_mut_slice())!={len(want)}: return false',
            f'\treturn buf.as_slice().eq_at(0,{lit(want)})'])
    return '\n'.join(tests)+'\n'

def outputs(oracle):
    rows=table(oracle)
    expected=(oracle/'output.jsonl').read_bytes().splitlines()
    assert len(rows)==len(expected)
    tests=['''fn xcli_co_test(row: u32, want: Slice[u8]) -> bool:
	facets fuel
	var tape: FixedArray[u32, 32768]=fixed_new()
	var result: FixedArray[u8, 16384]=fixed_new()
	var doc: FixedArray[u8, 32768]=fixed_new()
	var dst: FixedArray[u8, 16384]=fixed_new()
	let n=xcli_output(g: XCLI_GRAMMAR, row:, edit tape: tape.as_mut_slice(), edit result: result.as_mut_slice(), edit doc: doc.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
''']
    for i,(row,want) in enumerate(zip(rows,expected)):
        tests.extend([f'pub fn test_xcli_output_{i}() -> bool:', '\tfacets fuel',
            f'\treturn xcli_co_test(row: {row}, want: {lit(want)})'])
    return '\n'.join(tests)+'\n'


def limits(oracle):
    row = table(oracle)[0]
    original = (oracle.parents[1]/'oracle/grammar.bin').stat().st_size
    tests = []
    for i, (output, refused, text) in enumerate(json.loads((oracle/'deep.json').read_text())):
        want = text.encode()
        op = output.encode()
        alt = refused.encode()
        size = original + 8 + len(op) + len(alt)
        tests.append(f'''pub fn test_xcli_deep_{i}() -> bool:
	facets fuel
	var g: FixedArray[u8, {size}]=fixed_new()
	var tape: FixedArray[u32, 32768]=fixed_new()
	var result: FixedArray[u8, 16384]=fixed_new()
	var doc: FixedArray[u8, 32768]=fixed_new()
	var dst: FixedArray[u8, {len(want)}]=fixed_new()
	var p: u32=0
	xcli_p_b(edit d: g.as_mut_slice(), edit p:, s: XCLI_GRAMMAR)
	xcli_p_set(edit dst: g.as_mut_slice(), i: {row+28}, x: 0)
	xcli_p_set(edit dst: g.as_mut_slice(), i: {row+56}, x: p)
	xcli_p_s(edit d: g.as_mut_slice(), edit p:, s: {lit(op)})
	xcli_p_set(edit dst: g.as_mut_slice(), i: {row+60}, x: p)
	xcli_p_s(edit d: g.as_mut_slice(), edit p:, s: {lit(alt)})
	let n=xcli_output(g: g.as_slice(), row: {row}, edit tape: tape.as_mut_slice(), edit result: result.as_mut_slice(), edit doc: doc.as_mut_slice(), edit dst: dst.as_mut_slice())
	if n!={len(want)} or not dst.as_slice().eq_at(0,{lit(want)}): return false
	let slots=xcli_value_tokens(s: dst.as_slice(), edit slots: tape.as_mut_slice())
	if slots<=0: return false
	if xcli_value_tokens(s: dst.as_slice(), edit slots: tape.as_mut_slice().take_mut(as_u32(slots)))!=slots: return false
	return xcli_value_tokens(s: dst.as_slice(), edit slots: tape.as_mut_slice().take_mut(as_u32(slots)-1))== -1
''')
    return '\n'.join(tests)
