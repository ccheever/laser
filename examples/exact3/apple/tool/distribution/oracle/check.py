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
        for file in ("contract/cli/src/root.rs","apple/tool/src/lib.rs"):
            (tree/file).touch()
    for stem in ("auth","delivery"):
        src = Path(f"apple/tool/src/build/{stem}.rs")
        shutil.copy2(root/src, tree/src)
    (tool/"examples").mkdir(exist_ok=True)
    shutil.copyfile("oracle/vectors.rs", tool/"examples/distribution_vectors.rs")

from cases import literal, flag, private, archives

from cases import replay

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
    copy()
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
    source=join()
    (work/"distribution.lsrk").write_text(source)
    build=[laser,"build","distribution.lsrk","--release","--lean","--static-lib","libdistribution.a","--emit-abi","abi"]
    log=subprocess.run(build,cwd=work,env=native,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(log.stdout[-1600:],flush=True)
    log.check_returncode()
    match=re.search(r"(?:LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean)",log.stdout)
    a,n=[int(x) for x in match.groups() if x]
    evidence["rung1"]=dict(command="laser "+" ".join(build[1:]),approved=a,residual=n-a)
    tests=list(replay(rows))+list(private(extra))+list(archives(extra))+list(build_cases(extra))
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
    if "bench" in sys.argv:
        bench=json.loads(run(["cargo","run","--release","--locked","--offline","-q"],
                             Path("oracle/paired"),dict(os.environ,DIST_LIB=str(work))))
        print(bench)
        Path("benchmark.json").write_text(json.dumps(bench,indent=2)+"\n")
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print(evidence["rung2"])

if __name__=="__main__":
    verify()
