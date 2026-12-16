"""Build committed K independently. Regenerate test inputs only for comparison."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
env = os.environ
target = Path(env["CARGO_TARGET_DIR"]).resolve()
work = target / "gpu-measurements"
work.mkdir(parents=True, exist_ok=True)
tmp = tempfile.TemporaryDirectory(dir=work)
env["TMPDIR"] = tmp.name
if sys.platform=="darwin":
    # Apple's ld understands the host SDK's arm64e.x1 TAPI stubs.
    Path(tmp.name,"ld64.lld").symlink_to(subprocess.check_output(["xcrun","--find","ld"],text=True).strip())
    env["PATH"]=tmp.name+os.pathsep+env["PATH"]
laser = env["LASER"]
mode = sys.argv[1:]
src = work / "measure.lsrk"
abi = work / "abi"
rust = Path(env.get("RUST_TREE", tmp.name)).resolve()
ref = rust/"gpu/measurements"
report = dict(host=platform.platform())
section = report["tools"] = {}
def run(*args, reject=False, cwd=None):
    cmd = shlex.join(list(map(str,args)))
    for name, label in [(laser,"$LASER"),(str(target),"$CARGO_TARGET_DIR"),(str(rust),"$RUST_TREE")]:
        cmd = cmd.replace(name,label)
    print(cmd,flush=True)
    section.setdefault("commands",[]).append(cmd)
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if bool(p.returncode) != reject:
        raise RuntimeError((p.stdout+p.stderr)[-3500:])
    return p.stdout

def join():
    return "".join(re.sub(r"(?m)^from .*\n","",Path(f).read_text()).replace("pub record ","record ")+"\n"
                   for f in Path("order").read_text().split())
raw = join()

def build():
    src.write_text(raw)
    if abi.exists(): shutil.rmtree(abi)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libmeasure.a")

def oracle():
    for name in ["admission","frame_bar","frame_bar_tests"]:
        shutil.copyfile(ref/(name+".rs"),work/(name+".rs"))
    shutil.copyfile("oracle/threshold.rs",work/"threshold.rs")
    run("rustc","--edition=2024","-Awarnings",work/"threshold.rs","-o",work/"threshold")
    data=run(work/"threshold")
    (work/"threshold.lsrk").write_text(data)
    assert data==Path("oracle/threshold.lsrk").read_text()
    return data

def main():
    global section
    if mode==["build"]:
        build()
        return
    report["compiler"]=run(laser,"--version").strip()
    report["compiler_pin"]=re.search("git=([0-9a-f]+)",report["compiler"])[1]
    assert report["compiler_pin"]==env["K_PIN"]
    report["rust_pin"]=run("git","-C",rust,"rev-parse","HEAD").strip() if (rust/".git").exists() else env["EXACT3_PIN"]
    report["rustc"]=run("rustc","--version").strip()
    report["source_sha256"]=hashlib.sha256(raw.encode()).hexdigest()
    section=report["rung1"]={}
    build()
    v=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    n=v["lean_approved_sites"]
    section.update(approved=n,residual=v["lean_total_sites"]-n)
    section=report["rung2"]={}
    data=oracle()
    test=work/"test.lsrk"
    test.write_text(raw+data)
    t=json.loads(run(laser,"test",test,"--json"))
    assert t["ok"] and t["passed"]==data.count("pub fn test_")>0
    assert [e["status"] for e in t["entries"]]==["complete"]
    assert set(t["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    section.update(tests=t["passed"],arms=t["arms"])
    mutant=work/"mutant.lsrk"
    mutant.write_text(raw.replace("pair.native>limit","pair.native>=limit")+data)
    bad=json.loads(run(laser,"test",mutant,"--json",reject=True))
    assert bad["failed"]>0
    section["threshold_equality_mutant_failures"]=bad["failed"]
    (work/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
main()
