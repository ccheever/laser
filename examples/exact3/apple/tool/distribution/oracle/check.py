from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys
from join import join
from cases import build_cases, count_tests

work = Path(os.environ["TMPDIR"]).resolve()
tree = work / "exact3"
root = Path(os.environ["RUST_TREE"]).resolve()
tool = tree / "apple/tool"
laser = os.environ["LASER"]
native = os.environ.copy()
if native.get("AT_SDKROOT"):
    native["SDKROOT"] = native["AT_SDKROOT"]
    native["CLANG_NO_DEFAULT_CONFIG"]="1"
cargo = ["cargo", "run", "--locked", "--offline", "-q", "-p", "exact-apple-tool", "--example"]
commands = []

def run(args, cwd=work, env=None):
    cmd = " ".join(map(str, args)).replace(laser, "laser").replace(str(work), "$WORK").replace(str(Path.cwd()), ".")
    print(cmd, flush=True)
    commands.append(cmd)
    result=subprocess.run(args,cwd=cwd,text=True,env=env,capture_output=True)
    if result.returncode:
        print(result.stdout[:1800],result.stderr[-2200:])
        result.check_returncode()
    return result.stdout

def copy():
    if not tree.exists():
        shutil.copytree(root, tree, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    (tool/"build.rs").unlink(missing_ok=True)
    if not (tree/".git").exists():
        run(["git","init","-q"],tree)
        for file in ("contract/cli/src/root.rs","engine/carrier/src/build.rs","apple/tool/src/lib.rs"):
            (tree/file).touch()
    for stem in ("auth","delivery"):
        src = Path(f"apple/tool/src/build/{stem}.rs")
        shutil.copy2(root/src, tree/src)
    (tool/"examples").mkdir(exist_ok=True)
    shutil.copyfile("oracle/vectors.rs", tool/"examples/distribution_vectors.rs")

from cases import private, archives, replay
import fixtures, supplement, journey, arguments

def verify():
    snapshots = Path("../../../base/snapshot")
    newest = max(snapshots.iterdir())
    for f in Path("vendor/base").glob("*.lsrk"):
        assert f.read_bytes() == (newest/f.name).read_bytes(), f
    print("base",newest.name)
    pin = run([laser,"--version"]).strip()
    assert os.environ["K_PIN"] in pin
    evidence = dict(compiler_pin=os.environ["K_PIN"],compiler=pin,rust_pin=os.environ["EXACT3_PIN"],
                    rustc=run(["rustc","--version"]).strip(),host=platform.platform(),commands=commands)
    source=join()
    (work/"distribution.lsrk").write_text(source)
    build=[laser,"build","distribution.lsrk","--release","--lean","--static-lib","libdistribution.a","--emit-abi","abi"]
    log=subprocess.run(build,cwd=work,env=native,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(log.stdout[-1600:],flush=True)
    log.check_returncode()
    match=re.search(r"(?:LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean)",log.stdout)
    a,n=[int(x) for x in match.groups() if x]
    evidence["rung1"]=dict(command="laser "+" ".join(build[1:]),approved=a,residual=n-a)
    from adapter import manifest
    evidence["manifest_provider"]=manifest.build(work,native)
    if "build" in sys.argv:
        print(evidence["rung1"])
        return
    paired=["cargo","run","--release","--locked","--offline","-q"]
    lib=dict(os.environ,DIST_LIB=str(work),CARGO_TARGET_DIR=str(work/"paired"))
    for key in ("EXACT_HOURLY_PRIVATE_TARGET","EXACT_HOURLY_PRODUCTS"): lib.pop(key,None)
    if "bench" in sys.argv:
        bench=json.loads(run(paired, Path("oracle/paired"),lib))
        exe=str(work/"paired/release/distribution-paired")
        def rss(arm):
            pid=os.posix_spawn(exe,[exe,arm],lib)
            _,status,usage=os.wait4(pid,0)
            assert status==0
            return usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
        bench["peak_rss_bytes"]={arm:[rss(arm) for _ in range(3)] for arm in ["rust","k"]}
        print(bench)
        Path("benchmark.json").write_text(json.dumps(bench,indent=2)+"\n")
        return
    copy()
    import sign_in
    evidence["sign_in"]=sign_in.verify(root,work)
    shutil.copyfile("oracle/private.rs",tool/"examples/distribution_private.rs")
    recipe=(tool/"src/build/archive_recipes.rs").read_text()
    (tool/"examples/recipe.inc").write_text(recipe[recipe.index("fn rust_archive_in("):recipe.index("fn catalogue_flags(")])
    shutil.copyfile("oracle/extra.rs",tool/"examples/extra.inc")
    original=(root/"apple/tool/src/build/delivery.rs").read_text()
    helper=original[original.index("    fn hex("):original.index("    #[test]")]
    helper=re.sub(r"let now = std::time::SystemTime::now\(\).*?\.as_secs\(\);","let now = 2_000_000_000u64;",helper,flags=re.S)
    (tool/"examples/signed.inc").write_text(helper)
    extra=json.loads(run(cargo+["distribution_private"],tree))
    if "--record" in sys.argv: Path("oracle/private.json").write_text(json.dumps(extra,ensure_ascii=False)+"\n")
    assert extra==json.loads(Path("oracle/private.json").read_text())
    rows = json.loads(run(cargo+["distribution_vectors"],tree))
    saved = Path("oracle/assets.json")
    if "--record" in sys.argv: saved.write_text(json.dumps(rows,separators=(',',':'))+"\n")
    assert rows and rows==json.loads(saved.read_text())
    examples=tool/"examples"
    fixtures.extract(root, examples)
    probe=(examples/"distribution_private.rs").read_text()
    (examples/"distribution_more.rs").write_text(probe.replace('fn main() {','fn main() { more() }\nfn ordinary() {')+Path("oracle/fixtures.rs").read_text())
    more=json.loads(run(cargo+["distribution_more"],tree))
    path=Path("oracle/fixtures/host.json")
    if "--record" in sys.argv: path.write_text(json.dumps(more,ensure_ascii=False)+"\n")
    assert more==json.loads(path.read_text())
    tests=list(replay(rows))+list(private(extra))+list(archives(extra))+list(build_cases(extra))+list(supplement.tests(more))
    import exls_check, manifest_check, fragments
    evidence["manifest_tests"]=dict(native=manifest_check.run(False,native),wasm=manifest_check.run(True,native))
    shutil.copyfile("oracle/exls.rs", examples/"distribution_exls.rs")
    exls=json.loads(run(cargo+["distribution_exls"],tree))
    assert exls==json.loads(Path("oracle/fixtures/exls.json").read_text())
    evidence["requests"]=dict(native=exls_check.run(False,native),wasm=exls_check.run(True,native),vectors=len(exls))
    journey.extract(root, examples)
    launches=json.loads(run(cargo+["distribution_journey"],tree))
    assert launches==json.loads(Path("oracle/fixtures/journeys.json").read_text())
    tests+=list(journey.tests(launches))+list(arguments.tests(extra))+list(fragments.tests())
    (work/"replay.lsrk").write_text(source+"".join(tests))
    report=json.loads(run([laser,"test","replay.lsrk","--json","--pilot-fuel=100000000"],env=native))
    assert report["ok"] and report["passed"]==count_tests(tests) and [x["status"] for x in report["entries"]]==["complete"]
    evidence["rung2"]=dict(vectors=len(rows), passed=report["passed"], failed=report["failed"])
    (work/"wasm.lsrk").write_text(source+"".join(tests).replace("pub fn test_","@export_abi\npub fn test_"))
    wasm=[laser,"build","wasm.lsrk","--release","--lean","--target=wasm32","-o","distribution.wasm"]
    result=subprocess.run(wasm,cwd=work,capture_output=True,text=True)
    if result.returncode: print(result.stdout[-800:],result.stderr[-800:])
    result.check_returncode()
    a,n=map(int,re.search(r"LEAN (\d+)/(\d+)",result.stdout+result.stderr).groups())
    count=int(run(["node",Path("oracle/wasm.js").resolve(),"distribution.wasm",str(count_tests(tests))]))
    evidence["wasm"]=dict(command="laser "+" ".join(wasm[1:]),passed=count,approved=a,residual=n-a)
    evidence["rung2"].update(archives=len(extra["archives"])+len(more["archives"]),journey_assets=len(more["assets"]),
                             store_launches=sum(len(records) for _,records in launches),
                             configs=len(extra["build"]["configs"])+1,stage_sets=len(extra["build"]["stages"]))
    evidence["joined"]=supplement.joined(more,work,native)
    evidence["generated"]=json.loads(run(paired+["--","generate"],Path("oracle/paired"),lib))
    assert all(evidence["generated"][k]==1000000 for k in ("asset_maps","hooks","cargo_streams","recipes","links"))
    evidence["mutations"]=supplement.mutations(more,work,"--sweep" in sys.argv)
    import sweep
    evidence["argument_mutations"]=sweep.batch_result()
    evidence["request_mutations"]=sweep.request_result()
    for stem in ("manifest","fragments"): evidence[stem+"_mutations"]=sweep.new_result(stem)
    print(evidence["mutations"],flush=True)
    def script(name):
        command=["python3","-B",f"oracle/adapter/{name}.py"]
        commands.append(" ".join(command))
        subprocess.run(command,check=True)
    script("compare")
    shutil.copyfile("oracle/manifest.rs", examples/"distribution_manifest.rs")
    manifest_env=dict(os.environ,DIST_LIB=str(work),DIST_BINDINGS=str(work/"traced.rs"))
    fixed,count=json.loads(run(cargo+["distribution_manifest","--","1000000"],tree,manifest_env))
    assert fixed==json.loads(Path("oracle/fixtures/manifest.json").read_text()) and count==1000000
    evidence["manifest_tests"].update(vectors=len(fixed))
    evidence["generated"]["manifests"]=count
    script("controls")
    def result(name):
        return json.loads((work/(name+".json")).read_text())
    before,after=result("control"),result("linked")
    evidence["rung3"]=dict(claimed=False,reference_control=before[0],dependent_control=before[1],tests=after,
                           focused=result("focused"),controls=result("controls"))
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    assert len(before)==len(after)==2
    for i,(stock,k) in enumerate(zip(before,after)):
        for record in [stock,k]:
            assert record["suites"]>0 and record["passed"]>0 and record["filtered"]==0,record
            assert record["failed"]==len(record["failures"]),record
            assert bool(record["status"])==bool(record["failed"]),record
        assert stock["suites"]==k["suites"] and stock["ignored"]==k["ignored"]
        assert k["passed"]>=stock["passed"] and set(k["failures"])<=set(stock["failures"])
        if i==0: assert k["suites"]==4
        else: assert k["status"]==0
    print(evidence["rung2"])

if __name__=="__main__":
    verify()
