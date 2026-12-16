import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

here = Path.cwd()
api = Path(os.environ.get("LA_API", here.parent)).resolve()
out = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ.get("RUST_TREE") or ".").resolve()
if os.environ.get("RUST_TREE"): os.environ["RUST_TREE"]=str(rust)
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
files = Path("SOURCES").read_text().split()
consumers=Path("CONSUMERS").read_text().split()
files.remove("dispatch.lsrk")
files.remove("handoff.lsrk")
inputs = [api/"shared.lsrk",api/"vendor/layout/unit/lib.lsrk",api/"vendor/base/table.lsrk",
          api/"core/budget.lsrk",api/"core/lib.lsrk",api/"core/pages.lsrk",api/"core/marks.lsrk"]
inputs.extend(api/"text"/name for name in (api/"text/SOURCES").read_text().split())
focus=os.environ.get("LA_FAULT","")
if mode in ("fast","fingerprint"): assert focus in files+consumers+["dispatch.lsrk","handoff.lsrk"]
if focus: assert mode in ("fast","test","fingerprint")
if not focus: inputs.append(api/"core/types.lsrk")
if focus:
    files={"retirement.lsrk":["retirement.lsrk"], "checkpoint.lsrk":["checkpoint.lsrk"],
           "scheduler.lsrk":["scheduler.lsrk","cold.lsrk"],"cold.lsrk":["scheduler.lsrk","cold.lsrk"]}.get(focus,files)
    if focus in consumers: files=["checkpoint.lsrk","scheduler.lsrk","cold.lsrk","retirement.lsrk"]
    if focus not in ("shaping.lsrk","native.lsrk","services.lsrk","deterministic.lsrk"): inputs=[p for p in inputs if p.parent!=api/"text"]
source = "\n".join(p.read_text() for p in inputs + list(map(Path,files)))
if focus in ("dispatch.lsrk","handoff.lsrk") or mode=="linked":
    from linked import joined
    source=joined(api,here)
from consumer import load
if (not focus and mode!="linked") or focus in consumers:
    live,shared=load(api,out,consumers if not focus else [focus])
    if "exchange.lsrk" in shared:
        sys.path.insert(0,str(api/"oracle"))
        from imports import modules, consumer
        sys.path.pop(0)
        original=inputs[0].read_text()
        private,fields,_=modules(original)
        (out/"exchange.lsrk").write_text(fields)
        shared["exchange.lsrk"]=hashlib.sha256(fields.encode()).hexdigest()
        source=consumer(live+private+source[len(original):],fields,module="exchange.lsrk")
    else:
        source=live+source
commands = []

def run(*args, cwd=out, quiet=False):
    cmd = list(map(str,args))
    commands.append(" ".join(cmd).replace(laser,"laser").replace(str(out),"$OUT").replace(str(out.parent),"$CARGO_TARGET_DIR").replace(str(here),".").replace(str(rust),"$RUST_TREE"))
    env=os.environ.copy()
    if platform.system()=="Darwin" and cmd[:2]==[laser,"test"]: env["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
    p = subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,text=True,env=env)
    if p.returncode:
        if not quiet: print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

run.commands=commands

def reference():
    artifacts = run("cargo","build","--release","--offline","--locked","-p","exact-layout","--message-format=json",cwd=rust)
    libs = {a["target"]["name"]:Path(f) for a in map(json.loads,artifacts.splitlines())
            if a["reason"]=="compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    lib=libs["exact_layout"]
    block=rust/"layout/block/tests/tree_stores.rs"
    source=block.read_text().split("fn chain_styles",1)[1].split("#[test]",1)[0]
    (out/"chain.rs").write_text("fn chain_styles"+source)
    os.environ["CHAIN_INPUTS"]=str(out/"chain.rs")
    os.environ["BLOCK_TEST"]=str(block)
    os.environ["JOBS_TEST"]=str(rust/"layout/api/tests/jobs.rs")
    os.environ["PAIR_TEST"]=str(rust/"layout/api/tests/support/pair.rs")
    os.environ["FRAME_TEST"]=str(rust/"layout/api/tests/frame_stack.rs")
    return ["rustc","--edition=2024","-O","-Clto","-Cpanic=abort","--extern",f"exact_layout={lib}",*sorted({f"-Ldependency={p.parent}" for p in libs.values()})]

def replay(lines):
    chunks=[]
    for i,line in enumerate(lines):
        op,*args=line.split()
        if op=="name":
            s,name=args
            body=f'''let span=la_job_solver_name({s})
	let text=LA_JOB_SOLVERS
	return span.count=={len(name)} and text.eq_at(span.start,b"{name}")'''
        elif op=="poll":
            r,s,n,ready,left,cost=args
            body=f'''facets fuel
	var c=la_layout_checkpoints_poll(LaBudget(remaining: {r}, spent: {s}))
	var done: u32=0
	for j in 0..<{n}:
		if not la_layout_checkpoints_charge(edit c: c): break
		done=done+1
	let b=la_layout_checkpoints_restore(c)
	return (done=={n})=={ready} and b.remaining=={left} and b.spent=={cost}'''
        elif op=="finish":
            units,n,left,cost=args
            body=f"""facets fuel
	var c=la_layout_checkpoints_run_to_completion(la_budget_new({units}))
	for i in 0..<{n}:
		if not la_cold_checkpoint_resume(c): return false
		if not la_layout_checkpoints_charge(edit c: c): return false
	let b=la_layout_checkpoints_restore(c)
	return b.remaining=={left} and b.spent=={cost} and la_cold_checkpoint_resume(c)==({left}!=0)"""
        elif op=="release":
            n,u,r,s,d=args
            body=f"facets fuel\n\treturn la_jobs_release_case(n: {n}, units: {u}, want: {r}, spent: {s}, done: {d})"
        elif op=="ticket":
            session,g,j,idx,ng,e,r,arm,live,cached=args
            body=f"""facets fuel
	let t=la_jobs_sample_ticket(session: {session}, generation: {g}, serial: {j}, index: {idx}, generation_node: {ng}, epoch: {e}, run: {r})
	return la_jobs_ticket_case(t:, arm: {arm}, expected: {live}, cached: {cached})"""
        elif op=="glyph":
            first,prev,a,b,font,want=args
            body=f"facets fuel\n\treturn la_jobs_check_case(first: {first}, prev: {prev}, c0: {a}, c1: {b}, font: {font}, want: {want})"
        elif op=="pair":
            text,root,child,epoch,idx,gen,member,ok,n,nxt,parent,got,reads,turn,display=args
            def lit(x): return 'b"'+''.join(f"\\x{b:02x}" for b in bytes.fromhex(x[1:]))+'"'
            body=f"""var p=LaJobsPair(root: {root}, child: {child}, epoch: {epoch}, reads: {int(reads)-2}, styles: 2)
	let key=LaNodeKey(index: {idx}, generation: {gen})
	if la_jobs_pair_contains(p:, key:)!={member}: return false
	if la_jobs_pair_check(edit p:, key:, hidden: false, own: false, below: false)!={ok}: return false
	let next=la_jobs_pair_child(edit p:, key:)
	if next!={nxt} or (next!=0)!=({n}==1) or la_jobs_pair_parent(key)!={parent}: return false
	let text={lit(text)}
	let size=la_jobs_pair_text(p:, key:, text:)
	return size=={len(got[1:])//2} and text.eq_at(0,{lit(got)}) and p.reads=={reads} and p.epoch=={turn} and la_jobs_pair_display(key)=={display}"""
        elif op=="chain":
            n,kind,display,size,epoch,digest=args
            body=f"facets fuel\n\treturn la_jobs_chain(n: {n}, kind: {kind}, display: {display}, size: {size}, epoch: {epoch})=={digest}"
        elif op=="pairdrop":
            a,b,c=args
            body=f"""var p=LaJobsPair(root: 0, child: 0, epoch: 0, reads: 0, styles: 2)
	if la_jobs_pair_drop(edit p:)!={a}: return false
	if la_jobs_pair_drop(edit p:)!={b}: return false
	return la_jobs_pair_drop(edit p:)=={c}"""
        else: raise ValueError(op)
        chunks.append(f'pub fn test_la_jobs_{i}() -> bool:\n\t{body}\n')
    return "\n".join(chunks)

def test(src, mutant=False):
    from joincheck import scan
    if mode in ("fast","fingerprint"):
        from linked import focused
        small=focused(src,focus)
        if mode=="fingerprint":
            from audit import fingerprint
            return json.dumps(fingerprint(focus,src,small,out,api),sort_keys=True)
        src=small
    scan(src)
    (out/"jobs_test.lsrk").write_text(src)
    try:
        data=json.loads(run(laser,"test","jobs_test.lsrk","--target=native64","--json",quiet=mutant))
    except subprocess.CalledProcessError as exc:
        if not mutant or exc.returncode!=1: raise
        data=json.loads(exc.output)
    assert data["test_report_version"]==2 and data["entry_errors"]==0 and data["fuel_exhausted"]==0
    assert [(e["path"],e["status"]) for e in data["entries"]]==[("jobs_test.lsrk","complete")]
    cases=data["entries"][0]["tests"]
    assert cases and all(t["status"] in ("passed","failed") for t in cases)
    assert sum(t["status"]=="passed" for t in cases)==data["passed"]
    assert sum(t["status"]=="failed" for t in cases)==data["failed"]
    assert set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    if mutant:
        assert not data["ok"] and data["failed"]>0, "mutant survived"
        return [t["name"] for t in cases if t["status"]=="failed"]
    assert data["ok"] and not data["failed"]
    return {k:data[k] for k in ("passed","failed","arms")}

def base_versions():
    # Both copies are owned by the parent or the text producer. Compare
    # the functions in the shared join, without silently substituting a fork.
    snapshots=api.parents[1]/"base/snapshot"
    result={}
    for path in ("vendor/base/table.lsrk","text/vendor/base/text.lsrk"):
        p=api/path
        data=p.read_bytes()
        result[path]=dict(sha256=hashlib.sha256(data).hexdigest())
        candidates=sorted(snapshots.glob("[0-9][0-9][0-9]/"+p.name))
        if not candidates: continue # Standalone API copies omit the base tree.
        latest=candidates[-1]
        matches=[c.parent.name for c in candidates if c.read_bytes()==data]
        result[path].update(latest=latest.parent.name,matches=matches)
        assert latest.read_bytes()==data, (path,latest)
    return result

def joined_tests():
    return "\n".join(p.read_text() for p in (Path("oracle/dispatch.lsrk"),Path("oracle/frame_writes.lsrk")))

def main():
    if mode=="check":
        from audit import verify
        verify()
    if not focus:
        base=base_versions()
        print("Shared base",base)
    vectors=Path("oracle/vectors.txt")
    if mode in ("check","harvest"):
        run(*reference(),here/"oracle/main.rs","-o","make_vectors")
        actual=run("./make_vectors")
        if mode=="harvest":
            vectors=out/"vectors.txt"
            vectors.write_text(actual)
        assert actual==vectors.read_text()
    lines=vectors.read_text().splitlines()
    tests=Path("oracle/release.lsrk").read_text()+"\n"+Path("oracle/schedule.lsrk").read_text()+"\n"+Path("oracle/cold.lsrk").read_text()+"\n"+Path("oracle/shaping.lsrk").read_text()+"\n"+Path("oracle/native.lsrk").read_text()+"\n"+replay(lines)
    if focus in ("dispatch.lsrk","handoff.lsrk") or mode=="linked":
        from linked import reachable
        suite=source+"\n"+joined_tests()+"\n"+replay([l for l in lines if l.startswith("name ")])
        print(test(suite))
        return
    if focus in consumers:
        print(test(source+"\n"+Path("oracle",focus).read_text()+"\n"+replay([l for l in lines if l.startswith("name ")])))
        return
    if focus:
        tags={"retirement.lsrk":["release"],"checkpoint.lsrk":["name","poll"],"scheduler.lsrk":["poll","name","release"],"cold.lsrk":["poll","name","release","finish"],"shaping.lsrk":["ticket","glyph"],"native.lsrk":["ticket","glyph"]}[focus]
        support={"retirement.lsrk":["release"],"checkpoint.lsrk":[],"scheduler.lsrk":["schedule","cold","release"],"cold.lsrk":["schedule","cold","release"],"shaping.lsrk":["shaping","native"],"native.lsrk":["shaping","native"]}[focus]
        if focus in ("scheduler.lsrk","cold.lsrk"):
            extra=Path("checkpoint.lsrk").read_text()+"\n"+Path("retirement.lsrk").read_text()
        else: extra=""
        tests=extra+"\n"+"\n".join(Path("oracle",p+".lsrk").read_text() for p in support)+"\n"+replay([l for l in lines if l.split()[0] in tags])
    if not focus:
        tests+="\n"+Path("oracle/pair.lsrk").read_text()
        tests+="\n"+"\n".join(Path("oracle",name).read_text() for name in consumers)
        from traces import replay_calls
        corpus=json.loads(Path("oracle/calls.json").read_text())
        tests+="\n"+replay_calls(corpus)
    if not focus or focus in ("shaping.lsrk","native.lsrk"):
        # A constant lives in static storage, off the Wasm stack.
        tests+=f"""
pub fn test_la_jobs_text_suspension() -> bool:
	facets fuel
	let text=b"{'a'*65537}"
	let window=b"{'a'*65536}"
	let below=b"{'a'*65535}"
	if la_job_shape_cache(standing: true, same: false, text: below, cached: below)!=2: return false
	if la_job_shape_cache(standing: true, same: false, text: window, cached: window)!=2: return false
	if la_job_shape_cache(standing: true, same: false, text: window, cached: below)!=0: return false
	if la_job_shape_cache(standing: true, same: true, text:, cached: text)!=1: return false
	if la_job_compare_window(text: window, cached: window, start: 0, size: 65537, other: 65537)!=65536: return false
	if la_job_compare_text(text:, cached: text, start: 0)!=65536: return false
	if la_job_compare_text(text:, cached: text, start: 65536)!=1: return false
	return la_job_shape_cache(standing: true, same: false, text:, cached: text)==0
"""
    if not focus or focus=="native.lsrk":
        # Exercise the production ABI function itself, without copying its body.
        exports=Path("oracle/adapter/exports.lsrk").read_text()
        rehash,=re.findall(r"^pub fn la_jobs_rehash\([^\n]+\n(?:\t[^\n]+\n)+",exports,re.M)
        tests+="\n"+rehash+"\n"+Path("oracle/buckets.lsrk").read_text()
    trials=test(source+"\n"+tests)
    print(trials)
    if mode in ("harvest","test","fast","fingerprint"): return
    prod=out/"jobs.lsrk"
    prod.write_text(source+"\n"+Path("oracle/adapter/exports.lsrk").read_text()+("\n"+Path("oracle/bench.lsrk").read_text() if mode=="bench" else ""))
    lean={}
    for target,opts in [("native64",["--emit-abi",out,"--static-lib","libjobs.a"]),("wasm32",["-o","jobs.wasm"])]:
        flag="--target="+target
        d=json.loads(run(laser,"verify",prod,flag,"--lean","--json"))
        assert d["ok"] and d["lean_certify_ok"]
        a,t=d["lean_approved_sites"],d["lean_total_sites"]
        lean[target]=dict(approved=a,residual=t-a,total=t)
        run(laser,"build",prod,flag,"--release","--lean",*opts,"--json")
    print(lean)
    if mode!="bench":
        run(laser,"build","jobs_test.lsrk","--release","--lean","--target=wasm32","-o","tests.wasm","--json")
        wasm=int(run("node",here/"oracle/wasm.mjs","tests.wasm",trials["passed"]))
        print("Wasm replay",wasm)
    if mode in ("build","check"):
        # Include every producer and this group's complete production manifest.
        from joincheck import check
        joined,group=check(api,here,out,laser,run)
        linked_tests=joined_tests()
        from linked import reachable
        names=lambda src:set(re.findall(r"^(?:pub )?fn (\w+)",src,re.M))
        impl=names("\n".join(Path(p).read_text() for p in Path("SOURCES").read_text().split()+consumers))
        exercised=names(reachable(source+"\n"+tests)) | names(reachable(joined+"\n"+linked_tests))
        assert impl <= exercised, sorted(impl-exercised)
        group["functions_reachable_from_tests"]=len(impl)
        group["tests"]=test(joined+"\n"+linked_tests)
        run(laser,"build","jobs_test.lsrk","--release","--lean","--target=wasm32","-o","linked.wasm","--json")
        group["wasm"]=int(run("node",here/"oracle/wasm.mjs","linked.wasm",group["tests"]["passed"]))
        print("Joined build",group)
    if mode=="build": return
    if mode=="bench":
        from bench import bench
        return bench(here,out,reference,run)
    lib=out/"libgenerated_jobs.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=jobs_k","-O",
        out/"jobs.rs",f"-Lnative={out}","-lstatic=jobs","-o",lib)
    run(*reference(),here/"oracle/generated.rs","--extern",f"jobs_k={lib}","-o","generated")
    fields="seed utf8 invalid_utf8 compare cache request_valid valid_requests runs accepted_runs validate_chunks text_frames refused_text_frames".split()
    generated=dict(zip(fields,map(int,run("./generated").split())))
    assert generated["cache"]==1000006
    assert all(generated[k]>=1000000 for k in ("utf8","compare","cache","request_valid","runs","validate_chunks"))
    assert 0<generated["refused_text_frames"]<generated["text_frames"]==1000000
    assert 0<generated["accepted_runs"]<=generated["valid_requests"] and generated["invalid_utf8"]>0
    print("Generated comparisons",generated)
    from harvest import collect
    harvest,actual=collect()
    assert actual==Path("oracle/calls.json").read_text(),"test call trace changed"
    mutations=[("visible.remaining=1","visible.remaining=0"),("LA_JOB_RELEASE_RECORDS: u32=32","LA_JOB_RELEASE_RECORDS: u32=31"),("cancellations>=2","cancellations>2"),
               ("if next==0: return 1","if next==0: return 0"),
               ("return c.window.remaining>0","return c.window.remaining>=0"),
               ("and a.epoch==b.epoch","and a.epoch==a.epoch"),
               ("if n==LA_JOB_METRICS:", "if n>LA_JOB_METRICS:"),
               ("LA_JOB_GLYPHS: u32=1024","LA_JOB_GLYPHS: u32=1025")]
    mutations.extend([("if text.len>LA_JOB_TEXT: return 0","if text.len>=LA_JOB_TEXT: return 0"),
                      ("(edges[i]&192)==128","(edges[i]&224)==128"),
                      ("links[slot]=links[3]","links[slot]=0"),
                      ("data[p+1]=data[1]","data[p+1]=0"),
                      ("count>LA_JOB_GLYPHS","count>=LA_JOB_GLYPHS")])
    production={
        "serial*%0x9e3779b97f4a7c15":("serial*0x9e3779b97f4a7c15",{"test_la_jobs_pending_bucket","test_la_jobs_rehash_bucket"}),
        "h[6]=h[3]":("h[6]=0",{"test_la_jobs_wide_release"}),
        "c[4]=h[1]":("c[4]=0",{"test_la_jobs_wide_tickets"}),
    }
    mutations.extend((old,new) for old,(new,_) in production.items())
    for old,new in mutations:
        if old in production: assert source.count(old)==1,old
        assert old in source
        changed=source.replace(old,new)
        failed=test(changed+"\n"+tests,mutant=True)
        if old in production: assert production[old][1]<=set(failed),(old,failed)
        if old.startswith("if text.len>LA_JOB_TEXT"): assert "test_la_jobs_text_suspension" in failed
        if old.startswith("(edges[i]"): assert "test_la_jobs_wide_text" in failed
    from linked import reachable
    old,new="if not reserved or not la_graph_room(fifo:, count: 1):","if not reserved and not la_graph_room(fifo:, count: 1):"
    assert joined.count(old)==1
    test(joined.replace(old,new)+"\n"+linked_tests,mutant=True)
    mutations.append((old,new))
    print(len(mutations),"seeded mutations refused")
    sys.path.insert(0,str(here/"oracle/adapter"))
    from integrate import integrated
    suites,probes,faults,controls=integrated()
    called={fn for report in suites+probes for fn in report["runtime_calls"]}
    assert set(controls)==called, sorted(set(controls)^called)
    pin=Path(os.environ.get("KPORT","."))
    def revision(name,env):
        if name=="compiler" and os.environ.get("K_PIN"): return os.environ["K_PIN"]
        if env in os.environ: return os.environ[env]
        path=pin/(name+"-pin")
        if path.is_file(): return path.read_text().strip()
        root=Path(laser).resolve().parent if name=="compiler" else rust
        return run("git","rev-parse","HEAD",cwd=root).strip()
    origins={}
    for case,seq in corpus["cases"].items():
        for idx in seq:
            label=corpus["rows"][idx].split()[0]
            counts=origins.setdefault(label,{})
            counts[case]=counts.get(case,0)+1
    report=dict(shared=shared,base=base,host=platform.platform(),rustc=run("rustc","--version").strip(),
                compiler=revision("compiler","LASER_PIN"),exact3=revision("exact3","EXACT3_PIN"),
                compiler_binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),joined=group,
                adapter_sha256=hashlib.sha256(prod.read_bytes()).hexdigest(),rung1=lean,
                rung2=dict(generated=generated,per_case=origins,tests=trials,wasm=wasm,vectors=len(lines),harvest=harvest,unique_calls=len(corpus["rows"]),calls=sum(map(len,corpus["cases"].values())),mutations_refused=len(mutations),mutations=mutations),rung3=dict(suites=suites,probes=probes,faults=faults,exports_called=len(called),controls=controls,skips_refused=len(controls),substitutions_refused=len(controls)),commands=commands)
    report_path=out/"evidence.json"
    report_path.write_text(json.dumps(report,indent=2)+"\n")
    # The lead deliberately removes the report in its disposable group copy.
    # In the checkout only the target directory receives build products.
    if here.is_relative_to(out.parent) and not (here/"evidence.json").exists():
        with (here/"evidence.json").open("x") as f:
            f.write(report_path.read_text())
    print("Jobs evidence",report_path)

main()
