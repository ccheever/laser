import os, platform, json, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from rows import replay

mode=sys.argv[1] if len(sys.argv)>1 else "all"
if mode not in ("all","record","capture","portable","replay","k-only","bench","suffix","generated","probes","quick"):
    raise SystemExit("unknown commands check mode")
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True,exist_ok=True)
tmp=tempfile.TemporaryDirectory(dir=target,prefix="cli_")
work=Path(tmp.name)
tree=Path(os.environ.get("RUST_TREE",".")).resolve()
os.environ.update(TMPDIR=str(work))
laser=os.environ["LASER"]
report=dict(host=platform.platform(),commands={},rust_pin=os.environ.get("EXACT3_PIN"))
phase="rung1"

def run(*args,cwd=work):
    line=shlex.join(list(map(str,args))).replace(str(work),"$BUILD").replace(laser,"$LASER").replace(str(target),"$TARGET").replace(str(Path.cwd()),"$GROUP")
    report["commands"].setdefault(phase,[]).append(line)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True)
    if p.returncode:
        if args[1]=="test": print(json.loads(p.stdout)["failures"][:12])
        print(line,p.stdout[-2500:],flush=True)
        raise SystemExit(p.returncode)
    return p.stdout

def harvest():
    lines=run("cargo","build","--offline","--locked","--release","-p","exact-session","--message-format=json",cwd=tree)
    deps=work/"deps"
    deps.mkdir()
    libs={}
    for line in lines.splitlines():
        obj=json.loads(line)
        for f in obj.get("filenames",[]):
            if f.endswith((".rlib",".so",".dylib")):
                libs[obj["target"]["name"]]=f
                link=deps/Path(f).name
                if not link.exists(): link.symlink_to(f)
    args=["rustc","-O","-Cpanic=abort","--edition=2021","-Ldependency=deps"]
    for lib in ("exact_session","exact_engine_api","serde_json","exact_op","exact_diag","exact_session_host"):
        args+=["--extern",lib+"=deps/"+Path(libs[lib]).name]
    tests=tree/"session/src/state_tests.rs"
    case=tests.read_text().split("fn clock_command_reports_time_after_three_captured_firings")[1].split("\n}")[0]
    start=re.search(r"by_ms: Some\(([0-9.]+)\)",case)[1]
    end=re.search(r'target: Some\("\+(\d+)"',case)[1]
    seq=[(1,start)]+[(2,n) for n in re.search(r"for at in \[(.*?)\]",case)[1].split(", ")]+[(1,end+".")]
    words=re.findall(r'\["clock", "\+(\d+)"\]',(tree/"session/tests/scroll_clock.rs").read_text())
    seq+=[(1,n+".") for n in words]+[(0,"3."),(3,"5.")]
    rows=[f"({k},Verdict::Accepted,{n})" for k,n in seq]
    rows.extend(["(1,Verdict::Queued,7.)","(2,Verdict::Idle,0.5)","(1,Verdict::Accepted,0.25)"])
    (work/"walk.rs").write_text("["+ ",".join(rows)+"]")
    from private import extract
    shutil.copyfile("oracle/policy.rs",work/"policy.rs")
    extract(tree,work)
    shutil.copyfile("oracle/choices.rs",work/"choices.rs")
    shutil.copyfile("oracle/vectors.rs",work/"vectors.rs")
    run(*args,"vectors.rs")
    data=run("./vectors")
    saved=Path("oracle/vectors.jsonl")
    if mode=="capture": saved.write_text(data)
    assert data==saved.read_text() and data
    report["vectors"]=len(data.splitlines())
    return args

def main():
    global phase
    report["compiler_pin"]=re.search(r"git=(\w+)",run(laser,"--version"))[1]
    os.environ.setdefault("K_PIN",report["compiler_pin"])
    assert report["compiler_pin"]==os.environ["K_PIN"]
    report["rustc"]=run("rustc","--version").strip()
    body="\n".join(Path(f).read_text() for f in Path("sources.order").read_text().split())
    for f in Path("vendor/base").glob("*.lsrk"):
        if mode!="replay":
            snap=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snap/f.name).read_bytes()
            report.setdefault("base",{})[f.name]=snap.name
            print(f.name,"matches base",snap.name,flush=True)
        shutil.copyfile(f,work/f.name)
    shutil.copyfile("../types.lsrk",work/"types.lsrk")
    body=body.replace('"../types.lsrk"','"types.lsrk"')
    body=body.replace('"vendor/base/','"')
    (work/"commands.lsrk").write_text(body)
    if mode!="replay":
        report[phase]={}
        for arch in ("native64","wasm32"):
            r=json.loads(run(laser,"verify","commands.lsrk","--lean","--target="+arch,"--json"))
            assert r["ok"] and r["lean_certify_ok"]
            n=r["lean_approved_sites"]
            report[phase][arch]=dict(approved=n,residual=r["lean_total_sites"]-n)
        run(laser,"build","commands.lsrk","--release","--lean","--emit-abi",".","--static-lib","libcommands.a")
    phase="rung2"
    if mode not in ("k-only","replay"): args=harvest()
    if mode in ("all","record","suffix"):
        from after import build,compare as suffix
        phase="suffix"
        build(tree,work,args,run)
        if mode=="suffix":
            suffix(tree,work,target,Path(os.environ["SES_STOCK_EXACT"]),Path(os.environ["SES_LINKED_EXACT"]))
            return
        phase="rung2"
    if mode=="bench":
        phase="bench"
        shutil.copyfile("oracle/adapter/time.rs",work/"time.rs")
        shutil.copyfile("oracle/bench.rs",work/"bench.rs")
        code=Path("oracle/vectors.rs").read_text()
        (work/"turn.rs").write_text(code[code.index("fn turn("):code.index('include!("choices.rs")')])
        run(*args,"bench.rs","-Lnative=.","-lstatic=commands")
        rows=[list(map(float,x.split())) for x in run("./bench").splitlines()]
        report["bench"]=dict(workload="captured clock walk",fields=["walks","turns","input_row_bytes","rust_ns","k_ns","control_ns","sum"],raw=rows,extra_heap_bytes_by_inspection=[0,0])
        peaks={"rust":[],"k":[]}
        for i in range(len(rows)):
            for side in (("rust","k") if i%2==0 else ("k","rust")):
                peaks[side].append(json.loads(run("./bench",side)))
        report["bench"]["process_peak_kib_before_after"]=peaks
        print(report["bench"])
        Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    if mode in ("all","record","generated","portable","quick"):
        source=Path("oracle/vectors.rs").read_text().replace("fn main(){","fn main(){ generated(); return;")
        from adapter.install import project
        code=project((tree/"session/src/cli.rs").read_text())
        bridge=code[code.index("fn record(id:"):code.index("fn app(")]
        bridge+=Path("oracle/adapter/projections.rs").read_text()+Path("oracle/adapter/time.rs").read_text()
        bridge+=code[code.index("fn first_refusal("):code.index("fn work_ids(")]
        (work/"row_bridge.rs").write_text(bridge)
        shutil.copyfile("oracle/row_inputs.rs",work/"row_inputs.rs")
        (work/"generated.rs").write_text(source+"\n"+Path("oracle/generated.rs").read_text())
        run(*args,"generated.rs","-Lnative=.","-lstatic=commands","-Aunreachable_code")
        report["generated"]=json.loads(run("./generated","2000" if mode=="quick" else "1000000"))
        print(report["generated"],flush=True)
        if mode=="generated": return
    if mode in ("all","record","probes","portable","quick"):
        from adapter.probes import control
        report["controls"]=control(work,tree,run)
        print(len(report["controls"]["entries"]),"binding controls passed",flush=True)
        if mode=="probes": return
    if mode=="quick" and os.environ.get("SES_CLI_LINK")=="1":
        from adapter.install import install
        copy=work/"session-quick"
        shutil.copytree(tree,copy,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        install(copy,work)
        os.environ["CARGO_PROFILE_DEV_DEBUG"]="0"
        run("cargo","build","--offline","--locked","-p","exact-session",cwd=copy)
    tests=replay()
    (work/"suite.lsrk").write_text(body+"\n"+tests)
    d=json.loads(run(laser,"test","suite.lsrk","--pilot-fuel","50000000","--json"))
    assert d["ok"] and d["passed"]==tests.count("pub fn test_")>0
    assert [(e["path"],e["status"]) for e in d["entries"]]==[("suite.lsrk","complete")]
    assert set(d["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    report[phase]=dict(passed=d["passed"],arms=d["arms"])
    if mode=="replay": return
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    wasm=int(run("node",Path("oracle/wasm.js").resolve(),"suite.wasm"))
    assert wasm==d["passed"]
    report[phase]["wasm"]=wasm
    print(report[phase],flush=True)
    if mode in ("all","record","portable"):
        from sweep import sweep
        changes=report["mutations"]=sweep()
        refused=sum(r["refused"] for r in changes.values())
        sampled=sum(r["sampled"] for r in changes.values())
        from equivalence import equivalents
        reviewed=report["equivalent_mutations"]=equivalents(changes)
        assert refused+len(reviewed)==sampled>0
        print(refused,"mutations rejected,",len(reviewed),"equivalent",flush=True)
        if mode=="portable":
            (target/"commands-portable.json").write_text(json.dumps(report,indent=2)+"\n")
            return
        from integration import compare
        report["check_passed"]=compare(report,tree,target,work,mode=="record")
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        print("Package parity",report["package_parity"],"rung 3 passed",report["rung3_passed"],flush=True)
        suffix(tree,work,target,work/"stock-exact",work/"linked-exact")
        if not report["check_passed"]: raise SystemExit(1)

if __name__=="__main__": main()
