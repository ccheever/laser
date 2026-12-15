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
files.remove("dispatch.lsrk")
files.remove("handoff.lsrk")
inputs = [api/"shared.lsrk",api/"vendor/layout/unit/lib.lsrk",api/"vendor/base/table.lsrk",
          api/"core/budget.lsrk",api/"core/lib.lsrk",api/"core/pages.lsrk",api/"core/marks.lsrk"]
inputs.extend(api/"text"/name for name in (api/"text/SOURCES").read_text().split())
focus=os.environ.get("LA_FAULT","")
if not focus: inputs.append(api/"core/types.lsrk")
if focus:
    files={"retirement.lsrk":["retirement.lsrk"], "checkpoint.lsrk":["checkpoint.lsrk"],
           "scheduler.lsrk":["scheduler.lsrk","cold.lsrk"],"cold.lsrk":["scheduler.lsrk","cold.lsrk"]}.get(focus,files)
    if focus!="shaping.lsrk": inputs=[p for p in inputs if p.parent!=api/"text"]
source = "\n".join(p.read_text() for p in inputs + list(map(Path,files)))
if focus in ("dispatch.lsrk","handoff.lsrk") or mode=="linked":
    from linked import joined
    source=joined(api,here)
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
    scan(src)
    (out/"jobs_test.lsrk").write_text(src)
    data=json.loads(run(laser,"test","jobs_test.lsrk","--target=native64","--json",quiet=mutant))
    assert data["ok"] and not data["failed"] and set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return {k:data[k] for k in ("passed","failed","arms")}

def main():
    vectors=Path("oracle/vectors.txt")
    if mode in ("check","harvest"):
        run(*reference(),here/"oracle/main.rs","-o","make_vectors")
        actual=run("./make_vectors")
        if mode=="harvest":
            vectors=out/"vectors.txt"
            vectors.write_text(actual)
        assert actual==vectors.read_text()
    lines=vectors.read_text().splitlines()
    tests=Path("oracle/release.lsrk").read_text()+"\n"+Path("oracle/schedule.lsrk").read_text()+"\n"+Path("oracle/cold.lsrk").read_text()+"\n"+Path("oracle/shaping.lsrk").read_text()+"\n"+replay(lines)
    if focus in ("dispatch.lsrk","handoff.lsrk") or mode=="linked":
        from linked import reachable
        suite=source+"\n"+Path("oracle/dispatch.lsrk").read_text()+"\n"+replay([l for l in lines if l.startswith("name ")])
        print(test(reachable(suite) if focus else suite))
        return
    if focus:
        tags={"retirement.lsrk":["release"],"checkpoint.lsrk":["name","poll"],"scheduler.lsrk":["poll","name","release"],"cold.lsrk":["poll","name","release","finish"],"shaping.lsrk":["ticket","glyph"]}[focus]
        support={"retirement.lsrk":["release"],"checkpoint.lsrk":[],"scheduler.lsrk":["schedule","cold","release"],"cold.lsrk":["schedule","cold","release"],"shaping.lsrk":["shaping"]}[focus]
        if focus in ("scheduler.lsrk","cold.lsrk"):
            extra=Path("checkpoint.lsrk").read_text()+"\n"+Path("retirement.lsrk").read_text()
        else: extra=""
        tests=extra+"\n"+"\n".join(Path("oracle",p+".lsrk").read_text() for p in support)+"\n"+replay([l for l in lines if l.split()[0] in tags])
    if not focus:
        tests+="\n"+Path("oracle/pair.lsrk").read_text()
        from traces import replay_calls
        corpus=json.loads(Path("oracle/calls.json").read_text())
        tests+="\n"+replay_calls(corpus)
    if not focus or focus=="shaping.lsrk":
        # A constant lives in static storage, off the Wasm stack.
        tests+=f"""
pub fn test_la_jobs_text_suspension() -> bool:
	facets fuel
	let text=b"{'a'*65537}"
	if la_job_compare_text(text:, cached: text, start: 0)!=65536: return false
	if la_job_compare_text(text:, cached: text, start: 65536)!=1: return false
	return la_job_shape_cache(standing: true, same: false, text:, cached: text)==0
"""
    trials=test(source+"\n"+tests)
    print(trials)
    if mode in ("harvest","test"): return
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
        run(laser,"build","jobs_test.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","tests.wasm","--json")
        wasm=int(run("node",here/"oracle/wasm.mjs","tests.wasm",trials["passed"]))
        print("Wasm replay",wasm)
    if mode in ("build","check"):
        # Include every producer and this group's complete production manifest.
        from joincheck import check
        joined,group=check(api,here,out,laser,run)
        linked_tests=Path("oracle/dispatch.lsrk").read_text()
        from linked import reachable
        names=lambda src:set(re.findall(r"^(?:pub )?fn (\w+)",src,re.M))
        impl=names("\n".join(Path(p).read_text() for p in Path("SOURCES").read_text().split()))
        exercised=names(reachable(source+"\n"+tests)) | names(reachable(joined+"\n"+linked_tests))
        assert impl <= exercised, sorted(impl-exercised)
        group["functions_reachable_from_tests"]=len(impl)
        group["tests"]=test(joined+"\n"+linked_tests)
        run(laser,"build","jobs_test.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","linked.wasm","--json")
        group["wasm"]=int(run("node",here/"oracle/wasm.mjs","linked.wasm",group["tests"]["passed"]))
        print("Joined build",group)
    if mode=="build": return
    if mode=="bench":
        from bench import bench
        return bench(here,out,reference,run)
    from harvest import collect
    harvest,actual=collect()
    assert actual==Path("oracle/calls.json").read_text(),"test call trace changed"
    mutations=[("visible.remaining=1","visible.remaining=0"),("LA_JOB_RELEASE_RECORDS: u32=32","LA_JOB_RELEASE_RECORDS: u32=31"),("cancellations>=2","cancellations>2"),
               ("if next==0: return 1","if next==0: return 0"),
               ("return c.window.remaining>0","return c.window.remaining>=0"),
               ("and a.epoch==b.epoch","and a.epoch==a.epoch"),
               ("if n==LA_JOB_METRICS:", "if n>LA_JOB_METRICS:"),
               ("LA_JOB_GLYPHS: u32=1024","LA_JOB_GLYPHS: u32=1025")]
    mutations.extend([("links[slot]=links[3]","links[slot]=0"),
                      ("data[p+1]=data[1]","data[p+1]=0"),
                      ("count>LA_JOB_GLYPHS","count>=LA_JOB_GLYPHS")])
    for old,new in mutations:
        assert old in source
        changed=source.replace(old,new)
        try: test(changed+"\n"+tests,mutant=True)
        except subprocess.CalledProcessError as exc:
            assert exc.returncode==1 and json.loads(exc.output)["failed"]>0
        else: raise AssertionError(old+" survived")
    from linked import reachable
    old,new="if not reserved or not la_graph_room(fifo:, count: 1):","if not reserved and not la_graph_room(fifo:, count: 1):"
    assert joined.count(old)==1
    try: test(reachable(joined.replace(old,new)+"\n"+linked_tests),mutant=True)
    except subprocess.CalledProcessError as exc:
        assert exc.returncode==1 and json.loads(exc.output)["failed"]>0
    else: raise AssertionError(old+" survived")
    mutations.append((old,new))
    print(len(mutations),"seeded mutations refused")
    sys.path.insert(0,str(here/"oracle/adapter"))
    from integrate import integrated
    suites,probes=integrated()
    exports=set(re.findall(r'^pub fn (la_jobs_\w+)',Path("oracle/adapter/exports.lsrk").read_text(),re.M))
    called={fn for report in suites+probes for fn in report["runtime_calls"]}
    assert exports==called, sorted(exports ^ called)
    pin=Path(os.environ.get("KPORT","."))
    def revision(name,env):
        if name=="compiler" and os.environ.get("K_PIN"): return os.environ["K_PIN"]
        if env in os.environ: return os.environ[env]
        path=pin/(name+"-pin")
        if path.is_file(): return path.read_text().strip()
        root=Path(laser).resolve().parent if name=="compiler" else rust
        return run("git","rev-parse","HEAD",cwd=root).strip()
    report=dict(host=platform.platform(),rustc=run("rustc","--version").strip(),
                compiler=revision("compiler","LASER_PIN"),exact3=revision("exact3","EXACT3_PIN"),
                compiler_binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),joined=group,
                adapter_sha256=hashlib.sha256(prod.read_bytes()).hexdigest(),rung1=lean,
                rung2=dict(tests=trials,wasm=wasm,vectors=len(lines),harvest=harvest,unique_calls=len(corpus["rows"]),calls=sum(map(len,corpus["cases"].values())),mutations_refused=len(mutations),mutations=mutations),rung3=dict(suites=suites,probes=probes,exports_called=len(called)),commands=commands)
    report_path=out/"evidence.json"
    report_path.write_text(json.dumps(report,indent=2)+"\n")
    # The lead deliberately removes the report in its disposable group copy.
    # In the checkout only the target directory receives build products.
    if here.is_relative_to(out.parent) and not (here/"evidence.json").exists():
        with (here/"evidence.json").open("x") as f:
            f.write(report_path.read_text())
    print("Jobs evidence",report_path)

main()
