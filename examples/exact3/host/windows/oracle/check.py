import os, json, platform, subprocess, re, shutil, sys
from samples import verify_samples
from pathlib import Path
from startup import startup
from bypass import bypass, trace_calls, answer_controls
from recheck import joined, suite, platform_cases
from carrier import compare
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


def run(*args, cwd=None, reject=False, expected=None, capture=None):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=" ".join(map(str,args)).replace(laser,"laser").replace(str(d),"$TMPDIR").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    results["commands"].append([label,p.returncode])
    if capture is not None:
        capture.write_text(p.stdout)
    if (p.returncode!=expected if expected is not None else bool(p.returncode)!=reject):
        if capture is not None:
            print(f"{label} exited {p.returncode}, expected {expected}. Full output in {capture}",file=sys.stderr)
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
portable=suite(vectors,samples)
platform_tests=platform_cases()
def check(source, replay, reject=False):
    file=d/"cases.lsrk"
    file.write_text(source+replay)
    r=json.loads(run(laser,"test",file,"--json",reject=reject))
    complete_entry(r, file)
    assert r["failed"]>0 if reject else r["ok"] and r["passed"]>=len(vectors)
    return r
results["rung2"]=check(code,portable+platform_tests)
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
native=Path("win32.lsrk").read_text()
assert code.endswith(native)
base=code[:-len(native)]
for a,b in seeds:
    assert a in base
    check(base.replace(a,b),portable,True)
platform_seeds=[
    ("if reply!=0 and ((x|y)", "if reply==0 and ((x|y)"),
    ("0123456789abcdef","0123456789ABCDEF"),
    ("ArrowLeft|","ArrowLEFT|"),("n>=32768","n>32768"),("if vk==37 and alt","if vk==37 and not alt"),
    ("if prev==6: return 26","if prev==6: return 25"),
    ("if reply==-1:", "if reply==-2:"),("if prev==4 or prev==6:", "if prev==4:"),
    ("seconds*1000.0","seconds*100.0"),("delay>0.0","delay>=0.0"),
    ("if prev==6: return 7","if prev==6: return 5"),
    ("if prev==7 and not ok","if prev==7 and ok"),
    ("28-4*i","28-3*i"),("if not failed: return 0","if failed: return 0")]
for a,b in platform_seeds:
    assert native.count(a)==1, a
    check(base+native.replace(a,b),platform_tests,True)
results["mutations"]=len(seeds)+len(platform_seeds)
src=window/"src"
shutil.copy("oracle/adapter/win32.rs",src)
# Input::Stroke borrows a static str. Mirror the K constant verbatim.
keys, = re.findall(r'^const WIN_KEYS: Slice\[u8\]=b"([a-zA-Z |]+)"$',native,re.M)
(src/"keys.txt").write_text(keys)
results["carrier"]=compare(window,tree,d,run)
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
results["answer_controls"]=answer_controls(window,tree,d,run,samples,original)
results["bypass"]=bypass(window,tree,d,run,samples)
results["focused_samples"]=verify_samples(results["compiler"])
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
