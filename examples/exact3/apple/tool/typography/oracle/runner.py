import json
from pathlib import Path

def capture(work,tests,args,run):
    (work/"runner.rs").write_bytes(Path("oracle/runner.rs").read_bytes())
    (work/"support.inc").write_bytes((tests/"typography/support.rs").read_bytes())
    run(args+["runner.rs","-o","runner"])
    return run(["./runner"])

def cases(rows):
    chunks=[]
    for i,(family,fail,trace,code) in enumerate(rows):
        literal='b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(trace))+'"'
        chunks.append(f"""pub fn test_at_typography_runner_{i}() -> bool:
	facets fuel
	let trace={literal}
	var job: FixedArray[u32,4]=fixed_new()
	job[0]=1
	for j in 0..<trace.len:
		if not at_typography_step(family: {family}, operation: as_u32(trace[j]), sequence: j, failed: j+1=={fail}, edit job: job.as_mut_slice()): return false
	return job[0]==0 and job[2]=={code} and job[3]==trace.len
""")
    return "\n".join(chunks)+Path("oracle/runner_tests.lsrk").read_text()
