import json
from replay import lit
from vectors_verify import argv,word,field


def replay(oracle):
    tests=[(oracle/'session_next_edges.lsrk').read_text()]
    for i,(kind,_,expected) in enumerate(map(json.loads,(oracle/'verify.jsonl').read_text().splitlines())):
        if kind!='replays' or not expected:
            continue
        why=field(expected[0]['why'])
        assert all(c['why']==expected[0]['why'] for c in expected)
        packet=why+word(len(expected))
        spans=[]
        for row in expected:
            start=len(packet)
            packet+=argv(row['argv'])
            spans.append((start,len(packet)))
        tests.append(f'''pub fn test_xcli_next_projection_{i}() -> bool:
	facets fuel
	let d={lit(packet)}
	var rows=XcliSessionReplays(committed: d.len,pending: d.len,fact: 4,valid: 1)
	var pos: FixedArray[u32,2]=fixed_new()
	var span: FixedArray[u32,3]=fixed_new()''')
        for j,(start,end) in enumerate(spans):
            tests.append(f'''	if not xcli_session_next(edit rows:,packet: d,edit position: pos.as_mut_slice(),edit span: span.as_mut_slice()): return false
	if span[0]!={len(why)} or span[1]!={start} or span[2]!={end}: return false''')
            if j+1<len(spans):
                tests.append(f'	if pos[0]!={end} or pos[1]!={len(spans)-j-1} or rows.committed!=d.len: return false')
        tests.append('	return pos[0]==0 and pos[1]==0 and rows.committed==0 and rows.pending==0 and rows.valid==0 and rows.fact==0\n')
    # Never expose the beginning of a command from an inconsistent
    # count, a mispositioned cursor or a partial last argument.
    invalid=[
        ([0,1,7,1,0],12,1), ([0,2,1,0],8,1),
        ([0,1,0],0,0), ([0,2,1,0],0,0), ([0,1,1,0,0],0,0),
        ([0,1,1,1],0,0), ([0,0,1,0,1,0],0,0), ([0,2,1,0],16,1),
        ([0,2,1,0],0xffffffff,1), ([0xffffffff,1,1,0],0,0),
    ]
    for i,(words,at,left) in enumerate(invalid):
        d=b''.join(map(word,words))
        tests.append(f'''pub fn test_xcli_next_bad_{i}() -> bool:
	facets fuel
	return xcli_next_invalid(packet: {lit(d)},size: {len(d)},pending: {len(d)},fact: 4,valid: 1,at: {at},left: {left})
''')
    return '\n'.join(tests)
