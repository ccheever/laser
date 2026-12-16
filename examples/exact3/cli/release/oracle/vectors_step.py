import json
from replay import lit

def replay(oracle):
    cases=[]
    for i,line in enumerate((oracle/'step.jsonl').read_bytes().splitlines()):
        name,step,status,done,time,result=json.loads(line)
        args=f'done: {done},present: {status is not None},timed: {time is not None}'.lower()
        bits=int(time or 0)
        elapsed='~0' if bits==2**64-1 else 'as_u64(1)<<63' if bits==2**63 else str(bits)
        cases.append(f"""pub fn test_step_{i}() -> bool:
	facets fuel
	return xcli_step_test(event: {lit(name.encode())},step: {lit(step.encode())},status: {lit((status or '').encode())},{args},elapsed: {elapsed},expected: {lit(result.encode())})""")
    return (oracle/'step_vectors.lsrk').read_text()+'\n'+'\n'.join(cases)+'\n'

def wasm(oracle,w):
    (w/'step.json').write_text(json.dumps([json.loads(x) for x in (oracle/'step.jsonl').read_bytes().splitlines()]))
