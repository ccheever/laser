from pathlib import Path
import hashlib, json, os, platform, shutil, subprocess, sys, tempfile

root = Path.cwd()
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "loop-checks"
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
args = sys.argv[1:]
cargo = ["cargo","test","--offline","--locked","-p","exact-loop","--lib"]
def run(cmd, cwd=root, **kw):
    r = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    if r.returncode:
        print(r.stdout[-4000:])
        raise RuntimeError(cmd)
    return r.stdout

def overlay():
    dest = work / "overlay"
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in [".git","target","loop"] and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if not (dest/"loop").exists():
        shutil.copytree(tree/"loop",dest/"loop",symlinks=True)
    for file in ["tests.rs","tests/conflicts.rs","tests/file_cache.rs","tests/format.rs"]:
        assert (dest/"loop/src/checks"/file).read_bytes()==(tree/"loop/src/checks"/file).read_bytes()
    return dest

def harvest():
    dest = overlay()
    for stem,fixture in [("checks","harvest"),("checks/declared","paths"),("checks/format","hunks"),("checks/file_cache","names")]:
        rel="loop/src/"+stem+".rs"
        original=(tree/rel).read_text()
        extra=Path("oracle/"+fixture+".rs").read_text()
        if fixture=="harvest":
            extra+="\n"+Path("oracle/extra.rs").read_text()
            extra=extra.replace("// PRIVACY_ROWS",Path("oracle/scan.rs").read_text())
        if fixture=="paths":
            expr=original[original.index("let include ="):original.index("let mut findings")]
            extra=extra.replace("// INCLUDE_EXPRESSION",expr)
        if fixture=="hunks":
            expr=original[original.index("let (mut changed,"):original.index("let fix =\n            format!(\"rustfmt changes")]
            extra=extra.replace("// RUSTFMT_HUNKS",expr)
        wanted=original+"\n"+extra
        if (dest/rel).read_text()!=wanted: (dest/rel).write_text(wanted)
    cmd = cargo+["--","--exact","checks::harvest","checks::harvest_extra"]
    output = run(cmd,dest,env=dict(os.environ, CHECKS_VECTOR_DIR=str(work),CARGO_PROFILE_TEST_DEBUG="0",CARGO_TARGET_DIR=str(work/"oracle-target")))
    assert "2 passed" in output
    for name in ["word.lsrk","substitutes.jsonl","extra.jsonl"]:
        path = Path("oracle",name) if name.endswith("jsonl") else Path(name)
        if "record" in args:
            shutil.copy(work/name,path)
        assert path.read_bytes()==(work/name).read_bytes(), name
    return " ".join(cmd)

if __name__=="__main__" and "record" in args:
    print(harvest())
    sys.exit()

from vectors import stage

def check(d):
    count=stage(d)
    cmd=[laser,"test","replay.lsrk","--json"]
    report=json.loads(run(cmd,d))
    assert report["ok"] and report["entry_errors"]==0 and report["passed"]>0
    assert [e["status"] for e in report["entries"]]==["complete"]
    result=dict(command="laser "+" ".join(cmd[1:]),tests=report["passed"],vectors=count)
    print(result,flush=True)
    return result

def build(d):
    builds={}
    for name,extra in (("native",["--static-lib","libchecks.a","--emit-abi","abi"]),("wasm32",["--target=wasm32","-o","checks.wasm"])):
        cmd=[laser,"build","checks.lsrk","--release","--lean","--json"]+extra
        r=json.loads(run(cmd,d))
        assert r["ok"] and r["verification_mode"]=="lean4"
        builds[name]=dict(command="laser "+" ".join(cmd[1:]),approved=r["lean_approved"],residual=r["lean_total"]-r["lean_approved"])
    print(builds,flush=True)
    return builds

def main():
    if not __debug__:
        raise RuntimeError("Python assertions required")
    import report, fault, sweep, integration, generated, workspace, boundary
    if args not in ([],["bench"],["dev"]):
        raise SystemExit("usage: bash check.sh [bench|sweep|fault|dev|record|joined]")
    d=work/"stage"
    d.mkdir(exist_ok=True)
    if args!=["dev"]:
        assert (tree/"loop/src/checks.rs").is_file()
    results=check(d)
    builds=build(d)
    direct=int(run(["node","oracle/direct.cjs",d/"checks.wasm"]))
    assert direct==results["vectors"]
    print("Public Wasm ABI vectors",direct,flush=True)
    if args==["dev"]: return
    if args==["bench"]:
        from bench import bench
        Path("oracle/baseline.json").write_text(json.dumps(bench(tree,work,d,run),indent=2)+"\n")
        return
    ev=report.pins(tree,run)
    try:
        ev.update(lean=builds,differential=results,wasm_exports=direct)
        ev["wasm_replay"]=dict(command="bash check.sh fault",passed=fault.probe(d))
        assert ev["wasm_replay"]["passed"]==results["tests"]
        # Ensure Cargo cannot reuse a different overlay at a matching package ID.
        dest=overlay()
        (dest/"loop/build.rs").touch()
        results["oracle"]=harvest()
        ev["generated"]=generated.compare(tree,d,run)
        ev["capacity"]=boundary.compare(d)
        ev["mutations"]=sweep.run()
        dest=workspace.indexed(tree,work/"indexed")
        workspace.restore(tree,dest)
        stock=integration.execute(dest,work,tree,"stock")
        ev["stock"]=stock
        adapter=integration.adapt(dest,work,tree,d)
        report.compare(ev,stock,adapter,work,tree)
    finally:
        report.publish(ev)

if __name__=="__main__":
    main()
