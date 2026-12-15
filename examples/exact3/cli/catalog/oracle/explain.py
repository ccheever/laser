from parser_cases import loan
from replay import lit
import json

def explanations(oracle):
    rows=json.loads((oracle/'explain.json').read_text())
    payload=(oracle/'explain.bin').read_bytes()
    maximum=max(row[-1] for row in rows)
    tests=['''fn xcli_ce_test(args, target: Slice[u8], present: bool, want: Slice[u8]) -> bool:
	facets fuel
	var line: FixedArray[u8, 512]=fixed_new()
	let k=xcli_line(args:, edit dst: line.as_mut_slice())
	if k<0: return false
	var t: FixedArray[u64, 16384]=fixed_new()
	var b: FixedArray[u8, 65536]=fixed_new()
	var tape: FixedArray[u32, 32768]=fixed_new()
	var tmp: FixedArray[u8, 32768]=fixed_new()
	var dst: FixedArray[u8, CAP]=fixed_new()
	let n=xcli_explain(line: line.as_slice().take(as_u32(k)), target:, present:, edit t: t.as_mut_slice(), edit b: b.as_mut_slice(), edit tape: tape.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
'''.replace('CAP',str(maximum))]
    cursor=0
    for i,(args,target,at,n) in enumerate(rows):
        assert cursor==at
        cursor+=n
        want=payload[at:cursor]
        present=str(target is not None).lower()
        tests.extend([f'pub fn test_xcli_explain_{i}() -> bool:', '\tfacets fuel',
            f'\treturn xcli_ce_test(args: {lit(loan(args))}, target: {lit(target or "")}, present: {present}, want: {lit(want)})'])
    assert cursor==len(payload)
    return '\n'.join(tests)+'\n'
