def harvest(run,crate,package,cargo,work):
    # Instrument copies of call sites, leaving the oracle bodies intact.
    from pathlib import Path
    import re
    src=crate/"src"
    texts={f:f.read_text() for f in src.glob("*.rs")}
    try:
        for f,s in texts.items():
            if f.name=="lib.rs":
                s+="\n#[cfg(test)]\n"+Path("oracle/adapter/tags.rs").read_text()+Path("oracle/trace.rs").read_text()
            else:
                s=s.replace(".send_journaled(", ".traced_receipt(").replace(".send(", ".traced(")
            f.write_text(s)
        log=run("cargo","test",*cargo,"-p",package,"--lib","--","--nocapture","--test-threads=1")
    finally:
        for f,s in texts.items(): f.write_text(s)
    (work/"traces.log").write_text(log)
    cases=sum(map(int,re.findall(r"test result: ok\. (\d+) passed;",log)))
    assert cases>0
    rows=re.findall(r'TRACE ([0-9 truefals]+)',log)
    assert rows
    return rows,cases

def replay(rows):
    tests=[]
    for i,row in enumerate(rows):
        t,n,secure,v,moved,opened,ok,d,end,first,a,p=row.split()
        tests.append(f"""pub fn test_trace_{i}() -> bool:
	var state: FixedArray[u64, 5]=fixed_new()
	state[0]={n}
	state[1]={secure}
	let action=se_finish(edit state: state.as_mut_slice(), tag: {t}, verdict: {v}, disposition: {d}, moved: {moved}, opened: {opened}, ok: {ok})
	if action==8 or state[0]!={end} or state[1]!={first}: return false
	if (action&4)!=0:
		if se_present(edit state: state.as_mut_slice(), step: 2, revision: {a}, ok: true)!=3: return false
		if se_present(edit state: state.as_mut_slice(), step: 3, revision: {a}, ok: true)!=1: return false
		if state[2]!={a} or state[3]!={p}: return false
	return true

""")
    return "".join(tests)
