import json, os, platform, shutil, subprocess, sys
from pathlib import Path

env = os.environ
root = Path.cwd()
build = Path(env["CARGO_TARGET_DIR"]).resolve() / "carriers"
build.mkdir(exist_ok=True, parents=True)
laser = env["LASER"]
tree = Path(env["RUST_TREE"]).resolve()
version = subprocess.check_output([laser,"--version"],text=True).strip()
pin = next(field[4:] for field in version.split() if field.startswith("git="))
assert env["K_PIN"] in ("unidentified",pin)
evidence = dict(host=platform.platform(),rust_pin=env["EXACT3_PIN"],compiler_pin=pin,
                rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
stage = {}
def run(*cmd, cwd=build, expect=True):
    args = list(map(str,cmd))
    name = " ".join(args).replace(laser,"$LASER").replace(str(build),"$BUILD").replace(str(root),"$GROUP")
    stage.setdefault("commands",[]).append(name)
    print(name,flush=True)
    result = subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    if (result.returncode == 0) != expect:
        print(result.stdout[-2500:],result.stderr[-2500:])
        raise RuntimeError(name)
    return result.stdout

def sources():
    from assembly import assemble
    return assemble()

def compile_k():
    global stage
    stage = evidence["rung1"] = {}
    (build/"channel.lsrk").write_text(sources())
    from assembly import stage_imports
    stage_imports(Path(".."),build)
    vendor=Path("vendor/base/text.lsrk")
    matched=[p.parent.name for p in sorted(Path("../../base/snapshot").glob("*/text.lsrk")) if p.read_bytes()==vendor.read_bytes()]
    assert matched and matched[-1]==sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1].name
    print("text.lsrk matches",matched)
    stage["base"]=matched
    shutil.copy(vendor,build)
    for target in ("native64","wasm32"):
        data=json.loads(run(laser,"verify","channel.lsrk","--lean","--target="+target,"--json"))
        assert data["ok"] and data["lean_certify_ok"]
        n=data["lean_approved_sites"]
        stage[target]=dict(approved=n,residual=data["lean_total_sites"]-n)
    run(laser,"build","channel.lsrk","--lean","--release","--emit-abi",".","--static-lib","libcarrier.a")
    run(laser,"build","channel.lsrk","--lean","--release","--target=wasm32","-o","channel.wasm")

def reference():
    src=(tree/"session/src/carried.rs").read_text()
    def between(a,b):
        return src[src.index(a):src.index(b,src.index(a))]
    # Compile the private wake methods verbatim against opaque callback payloads.
    (build/"private.rs").write_text("impl Carried {\n"+between("    pub fn set_wake","    pub fn receive")+"}\n"+
        between("#[derive(Default)]\nstruct Inbox","    fn put(&self")+"}\n")
    shutil.copy("oracle/wake.rs",build)
    run("rustc","-Awarnings","--edition=2021","-O","wake.rs","-L.","-lstatic=carrier","-o","wake")
    return run("./wake")

def replay(vectors):
    # Used by the lead's runpy renderer.
    import runpy
    return runpy.run_path("oracle/render.py")["wake_tests"](vectors)

def suite():
    global stage
    stage = evidence["rung2"] = {}
    v=reference()
    if sys.argv[1:]==["bench"]:
        print(run("./wake","bench"))
        return
    path=Path("oracle/wake.tsv")
    if sys.argv[1:]==["record"]: path.write_text(v)
    assert path.read_text()==v
    stage["wake_vectors"]=len(v.splitlines())
    from render import replay
    src=(tree/"session/src/carried.rs").read_text()
    (build/"body.rs").write_text(src[src.index("/// Development observation"):src.index("    /// Open a hostless")]+"}\n")
    shutil.copy("oracle/trace.rs",build)
    run("rustc","-Awarnings","--edition=2021","trace.rs","-o","trace")
    trace=run("./trace")
    path=Path("oracle/trace.tsv")
    if sys.argv[1:]==["record"]: path.write_text(trace)
    assert trace==path.read_text()
    stage["streams"]=trace.count("#")
    stage["events"]=len(trace.splitlines())-stage["streams"]
    rows=[list(map(int,line.split())) for line in trace.splitlines() if line!="#"]
    stage["peak_sent"]=max(row[3] for row in rows)
    stage["peak_queued"]=max(row[4] for row in rows)
    stage["peak_delivery"]=max(len(row)-8 for row in rows)
    code=sources()+"\n"+replay()
    (build/"tests.lsrk").write_text(code)
    result=json.loads(run(laser,"test","tests.lsrk","--pilot-fuel","200000000","--native-timeout-ms","3600000","--json"))
    assert result["ok"] and not result.get("entry_errors") and result["passed"]==code.count("pub fn test_")
    if result.get("test_report_version")==2:
        assert [(x["path"],x["status"]) for x in result["entries"]]==[("tests.lsrk","complete")]
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    stage.update(passed=result["passed"],arms=result["arms"])
    run(laser,"build","tests.lsrk","--lean","--release","--target=wasm32","-o","tests.wasm")
    stage["wasm"]=int(run("node",root/"oracle/wasm.js","tests.wasm"))
    assert stage["wasm"]==result["passed"]
    shutil.copy("oracle/compare.rs",build)
    run("rustc","--edition=2021","-O","compare.rs","-L.","-lstatic=carrier","-o","compare")
    valid,invalid,saved,rejected=map(int,run("./compare").split())
    stage["generated"]=dict(valid=valid,invalid=invalid)
    stage["sources"]=dict(saved=saved,invalid=rejected)
    assert valid+invalid==saved+rejected==1000000
    # Use compact deterministic traces for the seeds. The storm and wide
    # cases exercise queue pressure once per arm above.
    import re
    compact=re.sub(r"@export_abi\npub fn test_ses_carrier_trace_(6|7|18|19)\(\) -> bool:\n\treturn ses_c_trace\([^\n]*\)\n","",code)
    from faults import batch, rejected
    seeded, faults = batch(compact)
    from sweep import verify, directed, directed_inputs, DIRECTED
    stage["samples"]=verify(pin)
    key=directed_inputs(pin,seeded)
    refresh=sys.argv[1:]==["refresh"]
    cached=None if refresh else directed(key)
    if cached is None:
        (build/"seeds.lsrk").write_text(seeded)
        result=json.loads(run(laser,"test","seeds.lsrk","--pilot-fuel","200000000",
                              "--native-timeout-ms","3600000","--json",expect=False))
        stage["rejected"]=rejected(result,faults)
        stage["fault_tests"]={key:result[key] for key in ("passed","failed","arms")}
        if refresh:
            assert subprocess.check_output([laser,"--version"],text=True).strip()==version
            assert key==directed_inputs(pin,seeded)
            DIRECTED.write_text(json.dumps(dict(inputs=key,rejected=stage["rejected"],
                                                 fault_tests=stage["fault_tests"]),indent=2)+"\n")
    else:
        assert cached["rejected"]==[label for label,_ in faults]
        stage.update(rejected=cached["rejected"],fault_tests=cached["fault_tests"])
        stage["directed_replay"]=cached["inputs"]["sha256"]
    from adapter.probe import probe
    stage["adapter_skips"],stage["adapter_replacements"],stage["callback_events"],stage["failed_control"]=probe(tree,build,run)
    assert subprocess.check_output([laser,"--version"],text=True).strip()==version
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    compile_k()
    pipe = sys.argv[1:] in (["pipe"], ["pipe-opt"])
    if not pipe and sys.argv[1:]!=["build"]: suite()
    if not sys.argv[1:] or pipe:
        from adapter.integration import integrated
        # The test-only unmatched seed lives outside the product module.
        overlay=build/"adapter"
        overlay.mkdir(exist_ok=True)
        from assembly import stage_imports
        stage_imports(Path(".."),overlay)
        shutil.copy(build/"text.lsrk",overlay)
        (overlay/"channel.lsrk").write_text(sources()+"\n"+Path("oracle/seed_hook.lsrk").read_text())
        run(laser,"build","channel.lsrk","--lean","--release","--emit-abi",".","--static-lib","libcarrier.a",cwd=overlay)
        if sys.argv[1:]:
            from adapter.pipe import run as run_pipe
            run_pipe(tree,overlay,build.parent,optimize=sys.argv[1:]==["pipe-opt"])
        elif not integrated(tree,overlay,evidence):
            raise SystemExit(1)
