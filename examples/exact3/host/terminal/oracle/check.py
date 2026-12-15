"""Generate all build products in scratch. Never change the source oracle."""
from collections import Counter
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

from replay import replay

env = os.environ
work = Path(env["TMPDIR"])
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
source = work / "terminal.lsrk"
archive = work / "libterminal.a"
committed = Path("oracle/vectors.txt")
tree = work / "reference"
crate = tree / "host/terminal"
evidence = dict(host=platform.platform(), compiler=env["K_PIN"], rust=env["EXACT3_PIN"],
                rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
                commands=[])
assert evidence["rustc"].startswith("rustc 1.100.1 ")

def run(*args, cwd=None, refuse=False):
    label = " ".join(map(str,args)).replace(laser,"laser").replace(str(work),"$TMPDIR")
    print(label, flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    evidence["commands"].append([label, p.returncode])
    if (p.returncode != 0) != refuse or (refuse and "FAIL test_" not in p.stdout+p.stderr):
        print(p.stdout[-4000:], p.stderr[-4000:])
        raise RuntimeError(label)
    return p.stdout

def cargo(command, *args):
    return run("cargo",command,"--offline","--locked","-p","exact-terminal",*args,cwd=tree)

def stock():
    rust = Path(env["RUST_TREE"])
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
    shutil.rmtree(crate)
    shutil.copytree(rust/"host/terminal", crate)
    (crate/"src/lib.rs").touch()
    (crate/"examples").mkdir(exist_ok=True)

def test(code, vectors):
    file = work / "cases.lsrk"
    file.write_text(code+"\n"+replay(vectors))
    result = json.loads(run(laser,"test",file,"--json"))
    assert result["ok"] and result["passed"] > 0, result
    return result["passed"]

code = "\n".join(f.read_text() for f in sorted(Path(".").glob("*.lsrk")))
if mode=="replay":
    print(test(code, committed.read_text()))
    sys.exit()
source.write_text(code)
build = json.loads(run(laser,"build",source,"--release","--lean","--emit-abi",work,
                       "--static-lib",archive,"--json"))
assert build["ok"] and build["verification_mode"]=="lean4"
evidence["rung1"] = dict(approved=build["lean_approved"],
                         residual=build["lean_total"]-build["lean_approved"])
env["TERM_BINDINGS"] = str(work/"terminal.rs")
if mode=="build":
    print(evidence["rung1"])
    sys.exit()
stock()
if mode=="bench":
    shutil.copyfile("oracle/bench.rs",crate/"examples/bench.rs")
    cargo("rustc","--config","profile.dev.package.exact-terminal.opt-level=3",
          "--example","bench","--","-Copt-level=3","-L",work,"-lstatic=terminal")
    samples = run(Path(env["CARGO_TARGET_DIR"])/"debug/examples/bench")
    print(samples)
    Path("oracle/bench.csv").write_text(samples)
    sys.exit()
env["TERM_VECTORS"] = str(work/"vectors.txt")
shutil.copyfile("oracle/harvest.rs",crate/"examples/harvest.rs")
cargo("run","--example","harvest")
vectors = Path(env["TERM_VECTORS"]).read_text()
if mode=="record":
    committed.write_text(vectors)
assert committed.read_text()==vectors, "reference drift"
count = test(code,vectors)
evidence["rung2"] = dict(three_arm_tests=count, vectors=Counter(l.split()[0] for l in vectors.splitlines()))
for old,new in [("mask&63","mask&62")]:
    assert code.count(old)==1
    file = work/"fault.lsrk"
    file.write_text(code.replace(old,new)+"\n"+replay(vectors))
    run(laser,"test",file,refuse=True)
evidence["rung2"]["mutations_refused"]=1
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
print(evidence["rung1"],evidence["rung2"])
