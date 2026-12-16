import os, json, platform, subprocess, re, shutil, sys
from pathlib import Path
from startup import startup
from bypass import bypass, trace_calls
from recheck import joined, suite
d = Path(os.environ["TMPDIR"])
laser = os.environ["LASER"]
tree = d/"tree"
window = tree/"host/windows"
def complete_entry(report, file):
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0
    entry, = report["entries"]
    assert entry["path"] == str(file) and entry["status"] == "complete", entry
    tests = entry["tests"]
    assert tests and all(t["status"] in ("passed", "failed") for t in tests)
    assert sum(t["status"] == "passed" for t in tests) == report["passed"]
    assert sum(t["status"] == "failed" for t in tests) == report["failed"]
    entry["path"] = "$TMPDIR/" + file.name


def identify():
    compiler = os.environ.get("LASER_PIN") or os.environ.get("K_PIN")
    if not compiler:
        compiler = subprocess.check_output(
            ["git", "-C", Path(laser).resolve().parent, "rev-parse", "HEAD"], text=True
        ).strip()
    rustc = subprocess.check_output(["rustc","--version"],text=True).strip()
    assert rustc.startswith("rustc 1.100.1 "), rustc
    return dict(rust=os.environ["EXACT3_PIN"],compiler=compiler,rustc=rustc,
                host=platform.platform(),commands=[])


if sys.argv[1:] == ["k-only"]:
    source = d / "win.lsrk"
    source.write_text(joined())
    for target in (["--static-lib",d/"libwin.a"],["--target=wasm32","-o",d/"win.wasm"]):
        subprocess.run([laser,"build",source,"--release","--lean",*target],check=True)
    sys.exit()

rust = Path(os.environ["RUST_TREE"])
results = identify()


def run(*args, cwd=None, reject=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=" ".join(map(str,args)).replace(laser,"laser").replace(str(d),"$TMPDIR").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    results["commands"].append([label,p.returncode])
    if bool(p.returncode)!=reject:
        print(p.stdout[-3000:])
        raise RuntimeError(label)
    print(label,p.returncode,flush=True)
    return p.stdout

def cargo(*args):
    return run("cargo","test","--offline","--locked","-p","exact-windows",*args,cwd=tree)

if tree.exists():
    shutil.rmtree(tree)
shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
(window/"src/lib.rs").touch()
source=(window/"tests/window.rs").read_text()
def passing(log):
    return sorted(re.findall(r"^test (\S+) \.\.\. ok$",log,re.M))
baseline = passing(cargo())
assert baseline
harvest = window/"tests/harvest.rs"
harvest.write_text(Path("oracle/harvest.rs").read_text()+source.replace("{dispatch, ","{"))
log=cargo("--test","harvest","--","--nocapture","--test-threads=1")
harvest.unlink()
vectors=re.findall(r"VECTOR (.*)",log)
assert len(vectors)>=50
assert vectors==Path("oracle/vectors.txt").read_text().splitlines(), "dispatch vectors changed"
results["vectors"]=len(vectors)
samples = startup(window,tree,d,run)
assert samples==json.loads(Path("oracle/startup.json").read_text()), "startup traces changed"
results["startup"]=len(samples)
results["stock_missing_calls"]=trace_calls(window,tree,d,run,samples,baseline,stock=True)
code=joined()
(d/"win.lsrk").write_text(code)
replay=suite(vectors,samples)
def check(source, reject=False):
    file=d/"cases.lsrk"
    file.write_text(source+replay)
    r=json.loads(run(laser,"test",file,"--json",reject=reject))
    complete_entry(r, file)
    assert r["failed"]>0 if reject else r["ok"] and r["passed"]>=len(vectors)
    return r
results["rung2"]=check(code)
build=json.loads(run(laser,"build",d/"win.lsrk","--static-lib",d/"libwin.a","--release","--lean","--emit-abi",d,"--json"))
results["rung1"]={"approved":build["lean_approved"],"residual":build["lean_total"]-build["lean_approved"]}
run(laser,"build",d/"cases.lsrk","--release","--lean","--target=wasm32","-o",d/"win.wasm")
results["wasm"]=int(run("node","oracle/wasm.js",d/"win.wasm"))
assert results["wasm"]==results["rung2"]["passed"]
seeds=[("return 16","return 10"),("if not windows","if windows"),("prev==6 and leave","prev==5 and leave"),("return 11","return 10"),("flags&2","flags&4"),("return 12","return 10"),("return 18","return 10"),("a!=0","a==0"),("i32_to_f64(value)","i32_to_f64(0)")]
seeds += [("and not stale and visible:", "and not stale:"),
          ("i32_to_f64(value)", "u32_to_f64(as_u32(value))")]
seeds += [("cannot read ", "read "), ("usage:", "usage!"), ("rebuild ", "build "),
          ("on Windows", "on Linux"), ("return 6+prev","return 5+prev")]
for a,b in seeds:
    assert a in code
    check(code.replace(a,b),True)
results["mutations"]=len(seeds)
src=window/"src"
original=(src/"lib.rs").read_text()
(src/"lib.rs").write_text(original[original.index("pub enum"):original.index("pub fn dispatch")]+Path("oracle/adapter/lib.rs").read_text())
shutil.copy("oracle/adapter/build.rs",window)
shutil.copy("oracle/adapter/main.rs",src)
shutil.copy(d/"win.rs",src/"bindings.rs")
assert startup(window,tree,d,run)==samples
log=cargo()
results["integration"]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",log)))
assert passing(log)==baseline and results["integration"]==len(baseline)
results["ffi_returns"]=trace_calls(window,tree,d,run,samples,baseline)
results["bypass"]=bypass(window,tree,d,run,samples)
(d/"evidence.json").write_text(json.dumps(results,indent=2)+"\n")
print("Evidence written to", d/"evidence.json", flush=True)
if "bench" in sys.argv:
    (window/"tests/bench.rs").write_text(source[:source.index("#[test]")]+"mod stock {\n"+original[original.index("pub use"):]+"\n}\n"+Path("oracle/bench.rs").read_text())
    log=cargo("--config",'profile.test.package.exact-windows.opt-level=3',"--test","bench",
              "--no-run","--message-format=json")
    artifacts=[json.loads(line) for line in log.splitlines() if line.startswith("{")]
    exe, = [a["executable"] for a in artifacts if a.get("executable") and a["target"]["name"]=="bench"]
    log=run("python3","oracle/measure.py",exe,"--nocapture","--test-threads=1")
    samples=re.findall("SAMPLE (.*)",log)+re.findall("VmHWM.*",log)
    assert len(samples)==17
    print("\n".join(samples))
    (d/"bench.txt").write_text("\n".join(samples)+"\n")
    (window/"tests/bench.rs").unlink()
