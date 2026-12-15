from work import *
def save_vectors(data):
    rows=sorted(set(data.splitlines()))
    return '\n'.join(rows)+'\n'
def replay_rows():
    result=Path('oracle/replay.lsrk').read_text()
    cases=Path('oracle/rows.txt').read_text().splitlines()
    for start in range(0,len(cases),24):
        packed=bytearray()
        for case in cases[start:start+24]:
            for i,x in enumerate(map(int,case.split())):
                assert i<255
                if x:
                    n=(x.bit_length()+7)//8
                    packed.extend([i,n])
                    packed.extend(x.to_bytes(n,'little'))
            packed.append(255)
        raw=''.join('\\x%02x'%x for x in packed)
        result+=f'\npub fn test_la_obs_batch_{start}() -> bool:\n\tfacets fuel\n\treturn la_obs_vectors(b"{raw}")==0\n'
    return result+messages(cases)

def messages(cases):
    from state import literal
    result=''
    for row in cases:
        v=list(map(int,row.split()))
        if v[0]!=5 or len(v)<=83:continue
        text=b''.join(x.to_bytes(8,'little') for x in v[84:])[:v[83]]
        if v[82]==101:
            solver,answer,actual=b'',b'',text.split(b'fresh sizing refusal ',1)[1]
            op=3
        else:
            left,actual=text.split(b' differs from fresh ',1)
            solver,answer=left.split(b' ',1)
            op=2
        result+=f"""
pub fn test_la_obs_message_{v[80]}() -> bool:
	facets fuel
	let want={literal(text)}
	var dst: FixedArray[u8, {len(text)}]=fixed_new()
	let n=la_obs_comparison_message(op: {op}, solver: {literal(solver)}, answer: {literal(answer)}, actual: {literal(actual)}, edit dst: dst.as_mut_slice())
	if n!=as_u64(want.len): return false
	for i in 0..<want.len:
		if dst[i]!=want[i]: return false
	return la_obs_comparison_message(op: 1, solver: want, answer: want, actual: want, edit dst: dst.as_mut_slice())==0
"""
    return result
