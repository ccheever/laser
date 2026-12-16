from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ["LINK_LIB"]).resolve()
tree = work / "tree"
laser = os.environ["LASER"]
commands = []
mode = sys.argv[1:] or ["all"]

def run(*cmd, cwd=work, env=None, expect=0):
    args = list(map(str,cmd))
    env = dict(os.environ, **(env or {}))
    if args[0]==laser and env.get("AT_SDKROOT"):
        env["SDKROOT"]=env["AT_SDKROOT"]
    label = " ".join(args).replace(laser,"laser").replace(str(work),"$WORK").replace(str(root),".")
    print(label,flush=True)
    p=subprocess.run(args,cwd=cwd,env=env,text=True,capture_output=True)
    commands.append(dict(command=label,status=p.returncode))
    if p.returncode!=expect:
        (work/"error.log").write_text(p.stdout+p.stderr)
        raise RuntimeError(p.stdout[:900]+p.stderr[-1300:])
    return p.stdout

def harvest():
    rust=Path(os.environ["RUST_TREE"]).resolve()
    if tree==rust or tree in rust.parents or tree.is_symlink(): raise ValueError(tree)
    if tree.exists() and (tree/"apple/tool").is_dir() and (work/"owned").exists() and (work/"rust.pin").exists() and (work/"rust.pin").read_text()==os.environ["EXACT3_PIN"]:
        import integrate
        integrate.restore()
        shutil.copyfile(rust/"apple/tool/src/build/swift_link.rs",tree/"apple/tool/src/build/swift_link.rs")
        return collect()
    if tree.exists():
        if not (work/"owned").exists() or tree==rust or tree in rust.parents: raise ValueError(tree)
        shutil.rmtree(tree)
    (work/"owned").touch()
    def ignore(d,names):
        if Path(d)==rust: return {".git","target"}|{n for n in names if rust/n in work.parents}
        return set()
    shutil.copytree(rust,tree,symlinks=True,ignore=ignore)
    run("git","init","-q",cwd=tree)
    (work/"rust.pin").write_text(os.environ["EXACT3_PIN"])
    collect()

def collect(overlay=False, changed=None):
    source=tree/"apple/tool/src/build/swift_link.rs"
    before=source.read_bytes()
    try:
        with source.open("a") as f:
            f.write("\n#[cfg(test)] mod link_oracle {\n"+Path("oracle/harvest.rs").read_text()+"\n}\n")
        output=work/"actual.json"
        output.unlink(missing_ok=True)
        log=run("cargo","test","--offline","--locked","-p","exact-apple-tool","--lib","link_oracle::harvest_link",cwd=tree,env={"LINK_LIB":str(changed or work),"LINK_VECTORS":str(output),"EXACT_HOURLY_PREBUILT":"cache:apple-device cache:apple-simulator","EXACT_HOURLY_PRODUCTS":str(work/"fixtures/run/products")})
        assert "1 passed; 0 failed" in log
        if changed is not None: return json.loads(output.read_text())
        if mode==["capture"] and not overlay: shutil.copyfile(output,"oracle/vectors.json")
        assert output.read_bytes()==Path("oracle/vectors.json").read_bytes(), "Rust answers changed"
    finally:
        source.write_bytes(before)

from replay import test_cases
import sections

def replay(body, name="replay", bad=False):
    path=name+".lsrk"
    (work/path).write_text(body)
    result=json.loads(run(laser,"test",path,"--json","--pilot-fuel","50000000",expect=int(bad)))
    entry,=result["entries"]
    assert entry["path"]==path and entry["status"]=="complete" and not result["entry_errors"]
    assert result["arms"]==["native-o3","native-asan-ubsan","pilot"] and not result["fuel_exhausted"]
    assert result["ok"]!=bad and bool(result["failed"])==bad
    assert sorted(t["name"] for t in entry["tests"])==sorted(re.findall(r'^pub fn (test_\w+)',body,re.M))
    return result["failed" if bad else "passed"]

def identity(body):
    compiler=run(laser,"--version")
    pin=re.search("git=([0-9a-f]+)",compiler)[1]
    assert pin[:12] in (work/"abi/link.rs").read_text().splitlines()[0]
    return dict(host=platform.platform(),compiler_pin=pin,exact3_pin=os.environ["EXACT3_PIN"],
        rustc=run("rustc","--version").strip(),source_sha256=hashlib.sha256(body.encode()).hexdigest(),
        compiler=compiler.strip(),commands=commands)

def main():
    if mode==["capture"]: return harvest()
    assert mode[0] in ("all","paths","controls","focus","products","probe","bench","build","adapter","syntax","replay","differential","sweep")
    stamp=Path("vendor/stamp/plist.lsrk").read_text()
    projected=Path("minimum.lsrk").read_text().split("\n",1)[1].replace("at_link_stamp_","ast_")
    assert projected in stamp
    newest=max(p for p in Path("../../../base/snapshot").iterdir() if p.is_dir() and p.name.isdigit())
    for path in sorted(Path("vendor/base").glob("*.lsrk")):
        assert path.read_bytes()==(newest/path.name).read_bytes(), path
        print(path, "matches snapshot",newest.name)
    for path in Path("vendor/num").glob("*.lsrk"):
        assert path.read_bytes()==(Path("../../../num")/path.name).read_bytes(), path
    import units
    body="\n".join(re.sub(r'^from .*$',"",Path(p).read_text(),flags=re.M) for p in units.standalone())+"\n"
    body=re.sub(r"^(?:  )+",lambda m:"\t"*(len(m[0])//2),body,flags=re.M)
    if mode==["products"]:
        import products
        return products.compare(body)
    (work/"link.lsrk").write_text(body)
    if mode==["sweep"]:
        import units,faults,equivalence
        results=faults.sweep(work,os.environ["K_PIN"],units.units())
        if not equivalence.accepted(equivalence.summarize(results)): sys.exit(1)
        return
    if mode==["syntax"]: return print(run(laser,"check","link.lsrk"))
    tests="\n".join(test_cases())+Path("oracle/private.lsrk").read_text()
    tests+="\n"+"\n".join(sections.cases())+Path("oracle/job.lsrk").read_text()
    tests+=Path("oracle/minimum.lsrk").read_text()+Path("oracle/host_refusal.lsrk").read_text()
    tests+=Path("oracle/progress.lsrk").read_text()
    focus=Path("oracle/decisions.lsrk").read_text()+Path("oracle/tables.lsrk").read_text()+Path("oracle/arguments.lsrk").read_text()
    stream=Path("oracle/stream.lsrk").read_text()
    tests+=focus+stream
    if mode==["replay"]:
        return print(replay(body+tests,"wide"))
    (work/"link.lsrk").write_text(body)
    build=run(laser,"build","link.lsrk","--release","--lean","--static-lib","liblink.a","--emit-abi","abi")
    print(build[:280])
    ok,total=(0,0) if "Lean CheckIr (no sites)" in build else map(int,re.search(r"(\d+)/(\d+) (?:CheckIr|sites)",build).groups())
    if mode==["controls"]:
        import controls
        return print(controls.controls(work,run))
    if mode==["paths"]:
        import sdk_cases
        if not (Path(os.environ["CARGO_TARGET_DIR"])/"debug").exists(): harvest()
        print(replay(body+stream+"\n".join(test_cases(["archive","link","source","fixtures","fold"])),"path_cases"))
        return print(sdk_cases.sdk_cases(work,run,4096))
    if mode==["focus"]:
        import owned
        print(replay(body+focus,"focus"))
        return print(owned.run_owned(work,run,4096))
    if mode==["probe"]:
        import probe
        harvest()
        return probe.probe(work,body,run,collect,identity)
    if mode==["bench"]:
        from timing import measure
        return measure(work,run)
    count=replay(body+tests)
    (work/"cases.lsrk").write_text(body+tests.replace("pub fn test_link_", "@export_abi\npub fn test_link_"))
    run(laser,"build","cases.lsrk","--release","--lean","--target=wasm32","-o","cases.wasm")
    assert int(run("node",root/"oracle/wasm.js",count))==count
    if mode==["build"]: return
    if mode==["adapter"]:
        from integrate import install,restore
        try:
            install()
            collect(True)
        finally: restore()
        return
    harvest()
    reduced=sections.sections(work,run,False)
    shutil.copyfile("oracle/generated.rs",work/"generated.rs")
    run("rustc","--edition=2021","-O","generated.rs","-L",".","-lstatic=link","-o","generated")
    import owned
    more=owned.run_owned(work,run,1_000_000)
    import sdk_cases
    more.update(sdk_cases.sdk_cases(work,run,1_000_000))
    generated=int(run("./generated"))
    assert generated==1_000_000
    # The three authored plans exercise flags. No product is needed to
    # distinguish a reversed BACK_GUARDS decision in the K emitter.
    needle="f[at_link_back_guards_bit]!=0"
    assert body.count(needle)==1
    guard_tests=list(test_cases(["guard"]))
    assert len(guard_tests)==3
    flipped=body.replace(needle, "f[at_link_back_guards_bit]==0")
    rejected=replay(flipped+"\n".join(guard_tests),"back_guard_flip",True)
    assert rejected==len(guard_tests)
    evidence=identity(body)
    import units,faults,equivalence
    results=faults.sweep(work,evidence["compiler_pin"],units.units())
    sweep=equivalence.summarize(results)
    evidence.update(rung1=dict(approved=ok,residual=total-ok),
        rung2=dict(passed_per_arm=count,wasm=count,native_version_comparisons=generated,generated=more,crate_vectors=len(list(test_cases())),projected_vectors=reduced,
                   private=count-len(list(test_cases()))-reduced,guard_flip_rejected=rejected,sweep=sweep,arms=["native-o3","native-asan-ubsan","pilot"],
                   mutation_command=faults.COMMAND,legacy_command="kmutate FILE --root . --jobs 1 --max 4 --seed 1 --out $WORK/FILE.tsv --run 'python3 -B survey.py FILE'"),
        rung3=dict(claimed=False,excluded="PID 1 termination case",tests={}))
    if mode==["all"]:
        import integrate,controls,probe
        evidence["rung2"]["adapter_controls"]=controls.controls(work,run)
        probe.probe(work,body,run,collect,identity)
        evidence["rung3"]["tests"]=integrate.integrated(collect,evidence)
        evidence["rung3"]["matched"]=integrate.matched(evidence["rung3"]["tests"])
    else:
        del evidence["rung3"]
        Path("differential.json").write_text(json.dumps(evidence,indent=2)+"\n")
        print(json.dumps(evidence["rung2"]))
        if not equivalence.accepted(sweep): sys.exit(1)
        return
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if not evidence["rung3"]["matched"] or not evidence["rung3"]["bundles"]: sys.exit(1)
    if not equivalence.accepted(sweep): sys.exit(1)

if __name__=="__main__": main()
