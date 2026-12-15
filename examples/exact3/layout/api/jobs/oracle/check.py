import hashlib, json, os, platform, subprocess, sys
from pathlib import Path

here = Path.cwd()
api = Path(os.environ.get("LA_API", here.parent)).resolve()
out = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
files = Path("SOURCES").read_text().split()
inputs = [api/"shared.lsrk",api/"vendor/layout/unit/lib.lsrk",api/"vendor/base/table.lsrk",
          api/"core/budget.lsrk",api/"core/lib.lsrk",api/"core/pages.lsrk",api/"core/marks.lsrk"]
inputs.extend(api/"text"/name for name in (api/"text/SOURCES").read_text().split())
source = "\n".join(p.read_text() for p in inputs + list(map(Path,files)))
commands = []

def run(*args, cwd=out):
    cmd = list(map(str,args))
    commands.append(" ".join(cmd).replace(laser,"laser").replace(str(out),"$OUT").replace(str(out.parent),"$CARGO_TARGET_DIR").replace(str(here),".").replace(str(rust),"$RUST_TREE"))
    env=os.environ.copy()
    if platform.system()=="Darwin" and cmd[:2]==[laser,"test"]: env["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
    p = subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,text=True,env=env)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def reference():
    artifacts = run("cargo","build","--release","--offline","--locked","-p","exact-layout","--message-format=json",cwd=rust)
    libs = {a["target"]["name"]:Path(f) for a in map(json.loads,artifacts.splitlines())
            if a["reason"]=="compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    lib=libs["exact_layout"]
    os.environ["JOBS_TEST"]=str(rust/"layout/api/tests/jobs.rs")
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
        elif op=="release":
            n,u,r,s,d=args
            body=f"facets fuel\n\treturn la_jobs_release_case(n: {n}, units: {u}, want: {r}, spent: {s}, done: {d})"
        else: raise ValueError(op)
        chunks.append(f'pub fn test_la_jobs_{i}() -> bool:\n\t{body}\n')
    return "\n".join(chunks)

def test(src):
    (out/"jobs_test.lsrk").write_text(src)
    data=json.loads(run(laser,"test","jobs_test.lsrk","--target=native64","--json"))
    assert data["ok"] and not data["failed"] and set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return {k:data[k] for k in ("passed","failed","arms")}

def main():
    vectors=Path("oracle/vectors.txt")
    if mode in ("check","harvest"):
        run(*reference(),here/"oracle/main.rs","-o","make_vectors")
        actual=run("./make_vectors")
        if mode=="harvest": vectors.write_text(actual)
        assert actual==vectors.read_text()
    lines=vectors.read_text().splitlines()
    tests=Path("oracle/release.lsrk").read_text()+"\n"+Path("oracle/schedule.lsrk").read_text()+"\n"+Path("oracle/cold.lsrk").read_text()+"\n"+replay(lines)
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
    if mode=="build": return
    if mode=="bench":
        from bench import bench
        return bench(here,out,reference,run)
    mutations=[("visible.remaining=1","visible.remaining=0"),("LA_JOB_RELEASE_RECORDS: u32=32","LA_JOB_RELEASE_RECORDS: u32=31"),("cancellations>=2","cancellations>2")]
    for old,new in mutations:
        assert old in source
        changed=source.replace(old,new)
        try: test(changed+"\n"+tests)
        except subprocess.CalledProcessError as exc:
            assert exc.returncode==1 and json.loads(exc.output)["failed"]>0
        else: raise AssertionError(old+" survived")
    sys.path.insert(0,str(here/"oracle/adapter"))
    from integrate import integrated
    suites=integrated()
    pin=Path(os.environ["KPORT"])
    report=dict(host=platform.platform(),rustc=run("rustc","--version").strip(),
                compiler=(pin/"compiler-pin").read_text().strip(),exact3=(pin/"exact3-pin").read_text().strip(),
                sha256=hashlib.sha256(source.encode()).hexdigest(),rung1=lean,
                rung2=dict(tests=trials,vectors=len(lines),mutations=mutations),rung3=suites,commands=commands)
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")

main()
