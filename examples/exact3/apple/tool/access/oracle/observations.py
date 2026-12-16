import json, re
from pathlib import Path

def between(src,start,end):
    a=src.index(start)
    return src[a:src.index(end,a)]

def harvest(ctx):
    tests=ctx.tool/"tests"
    status=(tests/"accessibility/status.rs").read_text()
    dup=(tests/"accessibility/duplicate.rs").read_text()
    seed=(tests/"alerts/action_duplicates.rs").read_text()
    sample=Path("oracle/observations.rs").read_text()
    gate=between(status,"#[test]","fn with_status_device<")
    gate=gate.replace("let [_, _, reads]", "capture(&snapshot, true);\n        let [_, _, reads]")
    gate=gate.replace("Ok((engine, scene, revision))","capture(&scene,false);\n        Ok((engine, scene, revision))")
    gate=gate.replace("let uncovered_order =", "capture(&scene,false);\n    let uncovered_order =")
    sample+=gate.replace('include_str!("authored-', 'include_str!("accessibility/authored-')
    sample+=between(status,"fn status_posts(","#[test]")
    start=status.index("fn status_receipt_requires_real")
    rows=between(status[start:],"let rows = [","status_posts(&rows)")
    sample+="fn original_rows()->Vec<&'static str>{"+rows+"rows.to_vec()}\n"
    sample+=between(seed,"const DEDUP_SEED_ANCHOR","const DIRECT_APP_HARNESS")
    sample+=between(dup,"fn parse_duplicate_counts(","fn assert_duplicates(")
    groups=re.findall(r'assert_(?:duplicates|missing)\(\s*&\w+,\s*(&\[[^\]]*\])',dup)
    assert len(groups)==9
    sample+="fn groups()->Vec<&'static [&'static str]>{vec!["+",".join(groups)+"]}\n"
    (tests/"access_sample.rs").write_text(sample)
    try:
        log,row=ctx.run("observers",ctx.cargo+["--test","access_sample","--","--nocapture","--test-threads=1"],cwd=ctx.tree)
        groups={}
        for line in log.splitlines():
            if "ACCESS [" in line:
                kind,*case=json.loads(line.split("ACCESS ",1)[1])
                groups.setdefault(kind,[]).append(case)
        assert set(groups)=={"status","visits","seed","inert"} and "3 passed;" in log
        for kind,cases in groups.items(): ctx.check_vectors(kind,cases)
        row.update(passed=3,vectors={k:len(v) for k,v in groups.items()})
    finally:
        (tests/"access_sample.rs").unlink()

def phase_code(result):
    if "Ok" in result: return 0
    error=result["Err"]
    if error.startswith("expected status transition markers"): return 1
    if error.startswith("status receipts preceded"): return 2
    phase=error.split(" posted ")[0]
    return 11+"initial mount unrelated change remove conceal hidden-mount hidden-change reveal".split().index(phase)

def work_code(result):
    if "Ok" in result: return 0,[result["Ok"]]
    error=result["Err"]
    for i,prefix in enumerate(["invalid digit", "number too large", "expected five", "candidate work ",
                               "expected a cold", "candidate work for"],1):
        if i==4 and not re.match("candidate work [0-9]",error): continue
        if error.startswith(prefix):
            return i,([] if i<4 else list(map(int,re.findall("[0-9]+",error))))
    raise ValueError(error)

def cases(ctx,only=None):
    lit=ctx.lit
    output=[]
    def emit(kind,i,body):
        if only and kind!=only: return
        output.append(f"\npub fn test_access_{kind}_{i}() -> bool:\n\tfacets fuel\n"+body)
    for i,(log,post,work) in enumerate(ctx.rows("status")):
        payload=b"".join(len(x.encode()).to_bytes(4,"little")+x.encode() for x in log)
        code,values=work_code(work)
        body=f"""	let log={lit(payload)}
	var dst: FixedArray[u64,3]=fixed_new()
	if at_access_posts(log)!={phase_code(post)}: return false
	if at_access_work(log:, checked: true, edit dst: dst.as_mut_slice())!={code}: return false
"""
        for j,v in enumerate(values): body+=f"\tif dst[{j}]!={v}: return false\n"
        emit("status",i,body+"\treturn true\n")
    for i,(log,checked,code,words) in enumerate(ctx.rows("limits")):
        payload=b"".join(len(x.encode()).to_bytes(4,"little")+x.encode() for x in log)
        body=f"""	var dst: FixedArray[u64,3]=fixed_new()
	for j in 0..<3: dst[j]=0xffffffffffffffff
	if at_access_work(log: {lit(payload)}, checked: {str(checked).lower()}, edit dst: dst.as_mut_slice())!={code}: return false
"""
        for j,v in enumerate(words+[2**64-1]*(3-len(words))):
            body+=f"\tif dst[{j}]!={v}: return false\n"
        emit("status","limit_"+str(i),body+"\treturn true\n")
    for i,(log,keys,counts) in enumerate(ctx.rows("visits")):
        body=f"\tlet log={lit(log)}\n\tvar dst: FixedArray[u64,1]=fixed_new()\n"
        for key,count in zip(keys,counts):
            body+=f"\tif at_access_visits(log:, key: {lit(key)}, edit dst: dst.as_mut_slice())!={int(count is not None)}: return false\n"
            if count is not None: body+=f"\tif dst[0]!={count}: return false\n"
        emit("visits",i,body+"\treturn true\n")
    # Test the anchor at offset zero before the large Swift source. A
    # backwards cursor must fail immediately instead of revisiting a hit.
    for i,(s,value) in enumerate(sorted(ctx.rows("seed"),key=lambda pair:len(pair[0]))):
        n=len(value.encode())
        emit("seed",i,f"""	let source={lit(s)}
	var dst: FixedArray[u8,{n}]=fixed_new()
	if at_access_seed(source:, edit dst: dst.as_mut_slice().take_mut({n-1}))!=-{n}: return false
	if at_access_seed(source:, edit dst: dst.as_mut_slice())!={n}: return false
	return dst.as_slice().eq_at(0,{lit(value)})
""")
    for i,(nodes,reads) in enumerate(ctx.rows("inert")):
        data=[0]*8
        data[5]=len(nodes)
        for key,gen,flags,parent,_ in nodes:
            data.extend([key,gen,flags,parent or 0,0,int(parent is not None),0,0])
        payload=b"".join(x.to_bytes(4,"little") for x in data)
        answer=bytes(int(n[-1]) for n in nodes)
        debug=""
        if reads: debug="\t\ttotal+=at_access_inert(rows: rows.as_slice(), id:)\n"
        emit("inert",i,f"""	let raw={lit(payload)}
	let expected={lit(answer)}
	var rows: FixedArray[u32,{len(data)}]=fixed_new()
	var entries: FixedArray[u64,1]=fixed_new()
	for j in 0..<rows.len: rows[j]=raw.read_u32_le(j*4)
	var total: u64=0
	for j in 0..<expected.len:
		let id=rows[8+8*j]
		let gated=scene_inert(nodes: rows.as_slice(), entries: entries.as_slice().take(0), effects: rows.as_slice().take(0), id:)
		if gated!=as_u32(expected[j]): return false
{debug}	return total=={reads}
""")
    return "".join(output)

def generated(ctx):
    tests=ctx.tool/"tests/accessibility"
    dup=(tests/"duplicate.rs").read_text()
    status=(tests/"status.rs").read_text()
    bodies=between(dup,"fn parse_duplicate_counts(","fn assert_duplicates(")
    bodies+=between(status,"fn status_posts(","#[test]")
    sample=between(status[status.index("fn status_receipt_requires_real"):],"let rows = [","status_posts(&rows)")
    bodies+="fn original_rows()->Vec<&'static str>{"+sample+"rows.to_vec()}\n"
    seed=(ctx.tool/"tests/alerts/action_duplicates.rs").read_text()
    bodies+=between(seed,"const DEDUP_SEED_ANCHOR","const DIRECT_APP_HARNESS")
    src=(ctx.tool/"tests/accessibility.rs").read_text()
    start=src.index("format!(",src.index("fn socket_path("))
    expr=src[start:src.index("))\n}",start)+1].replace("std::process::id()","pid")
    bodies+="fn socket(fixture:&str,pid:u32)->String{"+expr+"}"
    (ctx.work/"readers.rs").write_text(bodies)
    (ctx.work/"generated.rs").write_text(Path("oracle/generated.rs").read_text())
    ctx.run("generated_build",["rustc","-O","--edition=2021","generated.rs","-L","native=.","-l","static=access","-o","generated"])
    log,row=ctx.run("generated",["./generated"])
    total,malformed=map(int,log.split("COUNTS ")[1].split())
    row.update(seed=1267183,per_entry=total,invalid_utf8_per_entry=malformed,
               entries=["visits","posts","work","socket","seed"])
    assert malformed>0
    assert row["per_entry"]==1000000

def limits(ctx):
    status=(ctx.tool/"tests/accessibility/status.rs").read_text()
    reference=between(status,"fn status_law(","#[test]")
    sample=between(status[status.index("fn status_receipt_requires_real"):],"let rows = [","status_posts(&rows)")
    reference+="fn original_rows()->Vec<&'static str>{"+sample+"rows.to_vec()}\n"
    reference+=between(Path("oracle/generated.rs").read_text(),"fn work_code(","fn main()")
    (ctx.work/"status_reference.rs").write_text(reference)
    (ctx.work/"limits.rs").write_text(Path("oracle/limits.rs").read_text())
    rows=[]
    for flag,debug,extra in [("on","off",["--cfg","checked_counts"]),("off","on",[])]:
        ctx.run("limits_build_"+flag,["rustc","-O","--edition=2021","limits.rs","-L","native=.",
                "-l","static=access","-C","overflow-checks="+flag,"-C","debug-assertions="+debug,*extra,"-o","limits"])
        log,row=ctx.run("limits_"+flag,["./limits"])
        vectors=[json.loads(x) for x in log.splitlines() if x.startswith("[[")]
        assert vectors
        row.update(vectors=len(vectors),panics=sum(v[2]==7 for v in vectors))
        assert bool(row["panics"])==(flag=="on")
        rows.extend(vectors)
    ctx.check_vectors("limits",rows)
