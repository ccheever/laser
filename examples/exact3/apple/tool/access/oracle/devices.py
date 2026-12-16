from pathlib import Path
import json,re

def setup(ctx):
    simulator=ctx.tool/"src/simulator.rs"
    source=simulator.read_text()
    start=source.index("[",source.index("for stale in ["))
    end=source.index("] {",start)+1
    paths=source[start:end]
    names=set()
    for f in ("accessibility.rs","alerts.rs"):
        body=(ctx.tool/"tests"/f).read_text()
        names.update(re.findall(r'device\.tree\([^,]+, "([^"]+)"',body))
    assert len(names)==4
    declarations='fn stale_names(name:&str)->[String;3]{'+paths+'}\n'
    declarations+="fn access_documents()->Vec<&'static str>{vec!"+json.dumps(sorted(names))+"}\n"
    simulator.write_text(source+"\n"+declarations+Path("oracle/trees.rs").read_text())

def cases(ctx):
    tests=[]
    for i,(names,raw,error) in enumerate(ctx.rows("trees")):
        body=f"""
pub fn test_access_document_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,256]=fixed_new()
	let name={ctx.lit(names[0])}
"""
        for j,s in enumerate(names):
            body+=f"\tif at_simulator_tree(name:, which: {j}, edit d: dst.as_mut_slice())!={len(s)} or not dst.as_slice().eq_at(0,{ctx.lit(s)}): return false\n"
        body+=f"""	let raw={ctx.lit(raw)}
	var job: FixedArray[u64,21]=fixed_new()
	var reply: FixedArray[u64,8]=fixed_new()
	if at_simulator_tree_in(edit job: job.as_mut_slice(), done: reply.as_slice().take(0), bytes: b"", now: 1, edit error: dst.as_mut_slice())!=0 or job[2]!=1: return false
	for j in 0..<4: reply[j]=job[9+j]
	reply[6]=77
	reply[7]=as_u64(raw.len)
	if at_simulator_tree_in(edit job: job.as_mut_slice(), done: reply.as_slice(), bytes: raw, now: 2, edit error: dst.as_mut_slice())!=0: return false
"""
        if error is not None:
            body+=f"\treturn job[4]==3 and job[8]==1 and job[20]=={len(error.encode())} and dst.as_slice().eq_at(0,{ctx.lit(error)})\n"
        else:
            body+="""	if job[2]!=3: return false
	for j in 0..<4: reply[j]=job[9+j]
	reply[6]=0
	reply[7]=0
	if at_simulator_tree_in(edit job: job.as_mut_slice(), done: reply.as_slice(), bytes: raw, now: 3, edit error: dst.as_mut_slice())!=0: return false
	if job[2]!=4 or job[13]!=77 or job[15]!=as_u64(raw.len): return false
	for j in 0..<4: reply[j]=job[9+j]
	if at_simulator_tree_in(edit job: job.as_mut_slice(), done: reply.as_slice(), bytes: raw, now: 4, edit error: dst.as_mut_slice())!=0: return false
	return job[8]==1 and job[4]==0
"""
        tests.append(body)
    return "".join(tests)
