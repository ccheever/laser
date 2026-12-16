from pathlib import Path
import json,gzip
from replay import literal,data

def fill(size,values):
    return '\n'.join(f'\tsplits[{i}]={v}' for i,v in enumerate(values))

def tests():
    cases=[Path('oracle/route_limits.lsrk').read_text()]
    for i,raw in enumerate(gzip.decompress(Path('oracle/jobs.jsonl.gz').read_bytes()).splitlines()):
        _,part,bits,splits,routes,auth,surface,contacts,answer=json.loads(raw)
        mode={'emit':0,'host':1,'image':2,'list':3+bits[47]}[part]
        size=len(data(answer))
        cases.append(f'''@export_abi
pub fn test_at_job_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{size}]=fixed_new()
	var scratch: FixedArray[u8,131072]=fixed_new()
	var splits: FixedArray[u32,{max(1,len(splits))}]=fixed_new()
{fill(len(splits),splits)}
	let n=at_swift_job(flags: {literal(bits)}, mode: {mode}, splits: splits.as_slice().take({len(splits)}), routes: {literal(routes)}, auth: {literal(auth)}, surface: {literal(surface)}, contacts: {literal(contacts)}, edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,{literal(answer)})
''')
    return '\n'.join(cases)
