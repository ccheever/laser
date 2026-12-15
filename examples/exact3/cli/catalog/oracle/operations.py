from parser_cases import loan
from replay import lit
import json

def operations(oracle):
    rows=json.loads((oracle/'ops.json').read_text())
    payload=(oracle/'ops.bin').read_bytes()
    maximum=max(row[-1] for row in rows)
    tests=['''fn xcli_ct_test(args, target: Slice[u8], present: bool, want: Slice[u8]) -> bool:
	facets fuel
	var line: FixedArray[u8, 512]=fixed_new()
	let k=xcli_line(args:, edit dst: line.as_mut_slice())
	if k<0: return false
	var tape: FixedArray[u32, 32768]=fixed_new()
	var result: FixedArray[u8, 16384]=fixed_new()
	var doc: FixedArray[u8, 32768]=fixed_new()
	var dst: FixedArray[u8, CAP]=fixed_new()
	let n=xcli_operations(g: XCLI_GRAMMAR, line: line.as_slice().take(as_u32(k)), target:, present:, edit tape: tape.as_mut_slice(), edit result: result.as_mut_slice(), edit doc: doc.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
'''.replace('CAP',str(maximum))]
    cursor=0
    for i,(args,target,at,n) in enumerate(rows):
        assert cursor==at
        cursor+=n
        want=payload[at:cursor]
        present=str(target is not None).lower()
        tests.extend([f'pub fn test_xcli_ops_{i}() -> bool:', '\tfacets fuel',
            f'\treturn xcli_ct_test(args: {lit(loan(args))}, target: {lit(target or "")}, present: {present}, want: {lit(want)})'])
    assert cursor==len(payload)
    return '\n'.join(tests)+'\n'
