import os, json, platform, subprocess, re, shutil, sys
from pathlib import Path
from startup import startup, startup_cases
d = Path(os.environ["TMPDIR"])
rust = Path(os.environ["RUST_TREE"])
laser = os.environ["LASER"]
tree = d/"tree"
window = tree/"host/windows"
results = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f", compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",host=platform.platform(),commands=[])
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

if not tree.exists():
    shutil.copytree(rust,tree,symlinks=True)
shutil.rmtree(window)
shutil.copytree(rust/"host/windows",window)
(window/"src/lib.rs").touch()
source=(window/"tests/window.rs").read_text()
harvest = window/"tests/harvest.rs"
harvest.write_text(Path("oracle/harvest.rs").read_text()+source.replace("{dispatch, ","{"))
log=cargo("--test","harvest","--","--nocapture","--test-threads=1")
harvest.unlink()
vectors=re.findall(r"VECTOR (.*)",log)
assert len(vectors)>=50
Path("oracle/vectors.txt").write_text("\n".join(vectors)+"\n")
results["vectors"]=len(vectors)
samples = startup(window,tree,d,run)
Path("oracle/startup.json").write_text(json.dumps(samples,indent=2)+"\n")
results["startup"]=len(samples)
def tests():
    yield from startup_cases(samples)
    for i,vector in enumerate(vectors):
        args=", ".join(k+": "+v for k,v in zip("event a b w h stale visible shows result_code x y".split(),vector.split(),strict=True))
        yield f"@export_abi\npub fn test_win_{i}() -> bool:\n\treturn win_case({args})\n"
code=Path("dispatch.lsrk").read_text()+Path("main.lsrk").read_text()
(d/"win.lsrk").write_text(code)
replay=Path("oracle/replay.lsrk").read_text()+"\n".join(tests())
def check(source, reject=False):
    file=d/"cases.lsrk"
    file.write_text(source+replay)
    r=json.loads(run(laser,"test",file,"--json",reject=reject))
    assert r["failed"]>0 if reject else r["ok"] and r["passed"]>=len(vectors)
    return r
results["rung2"]=check(code)
build=json.loads(run(laser,"build",d/"win.lsrk","--static-lib",d/"libwin.a","--release","--lean","--emit-abi",d,"--json"))
results["rung1"]={"approved":build["lean_approved"],"residual":build["lean_total"]-build["lean_approved"]}
run(laser,"build",d/"cases.lsrk","--release","--lean","--target=wasm32","-o",d/"win.wasm")
results["wasm"]=int(run("node","oracle/wasm.js",d/"win.wasm"))
seeds=[("return 16","return 10"),("if not windows","if windows"),("prev==6 and leave","prev==5 and leave"),("return 11","return 10"),("flags&2","flags&4"),("return 12","return 10"),("return 18","return 10"),("a!=0","a==0"),("i32_to_f64(value)","i32_to_f64(0)")]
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
assert results["integration"]==4
Path("evidence.json").write_text(json.dumps(results,indent=2)+"\n")
if "bench" in sys.argv:
    (window/"tests/bench.rs").write_text(source[:source.index("#[test]")]+"mod stock {\n"+original[original.index("pub use"):]+"\n}\n"+Path("oracle/bench.rs").read_text())
    log=cargo("--config",'profile.test.package.exact-windows.opt-level=3',"--test","bench","--","--nocapture")
    samples=re.findall("SAMPLE (.*)",log)
    assert len(samples)==17
    print("\n".join(samples))
    Path("oracle/bench.txt").write_text("\n".join(samples)+"\n")
    (window/"tests/bench.rs").unlink()
