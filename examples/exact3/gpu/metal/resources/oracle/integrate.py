"""Link the lead's real import graph and use its overlay recipe in scratch."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

folder = Path.cwd()
os.chdir("..")
sys.path.insert(0, str(Path("oracle").resolve()))
from integration import integrate, counts
from join import joined

work = Path(os.environ["TMPDIR"])/"joined"
work.mkdir(exist_ok=True)
os.environ["CARGO_TARGET_DIR"]=str(work/"target")
os.environ["GM_WORK"]=str(work)
rust = Path(os.environ.get("RUST_TREE",work)).resolve()/"gpu"
tree = work/"gpu"
commands = []
def run(args, log, expected_failure=False):
    p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/log).write_text(p.stdout)
    name = " ".join(map(str,args)).replace(str(work),"$GM_WORK").replace(os.environ["LASER"],"$LASER").replace(str(rust),"$RUST_TREE/gpu")
    name=name.replace(str(work.parent),"$TMPDIR")
    if "GM_REFUSE" in os.environ:
        name = "GM_REFUSE="+os.environ["GM_REFUSE"]+" "+name
    commands.append(dict(command=name,exit=p.returncode))
    if bool(p.returncode)!=expected_failure:
        print(p.stdout[-3500:],file=sys.stderr)
        sys.exit(f"{name} exited {p.returncode} ({log})")
    return p.stdout

def cargo(root,*args):
    return ["cargo","test","--offline","--locked","--manifest-path",root/"Cargo.toml","-p","exact-gpu-metal",*args]

def names(log):
    return sorted(re.findall(r"^test (\S+) \.\.\. ok$", (work/log).read_text(), re.M))

def apple():
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust,tree,ignore=shutil.ignore_patterns("target",".git"))
    results=integrate(tree,["joined"],cargo,run)
    for f in ["indexed_indirect","spike"]:
        file=Path("metal/tests")/(f+".rs")
        assert (rust/file).read_bytes()==(tree/file).read_bytes()
        cases=re.findall(r"^#\[test\]\nfn (\w+)\(",(rust/file).read_text(),re.M)
        assert cases and all(name in names("metal.log") for name in cases)
        results[f]=len(cases)
    results["early_return"]=controls()
    return results

def controls():
    import controls as checks
    return checks.verify(tree,work,cargo,run)

if "controls" in sys.argv:
    print(controls())
    sys.exit()

def wasm():
    src=work.parent/"cases.lsrk"
    output=work/"vectors.wasm"
    expected=len(re.findall(r"^pub fn test_gm_resources_",src.read_text(),re.M))
    assert expected>0
    result=run([os.environ["LASER"],"build",src,"--target=wasm32","--release","--lean","-o",output],"vectors-build.log")
    verified=json.loads(run(["node","resources/oracle/wasm.mjs",output,str(expected)],"vectors-wasm.log"))
    verified["bytes"]=output.stat().st_size
    return verified

if "wasm" in sys.argv:
    print(wasm())
    sys.exit()

report= json.loads((folder/"evidence.json").read_text())
report["joined"]=joined(work,run,False)
report["joined"]["portable"]=json.loads(run(["node","oracle/portable.mjs",work/"metal_joined.wasm"],"portable.log"))
report["rung2"]["wasm32"]=wasm()
assert report["rung2"]["wasm32"]["passed"]==report["rung2"]["passed"]
import plan
os.chdir(folder)
try:
    plan.verify(work,run,report)
    import seams
    for name in ("tables","flight","effects","registry"):
        seams.execute(work.parent/name,name,run,report)
finally:
    os.chdir(folder.parent)
if platform.system()=="Darwin":
    report["rung3"]=apple()
    stock=Path(os.environ["TMPDIR"])/"frames.log"
    report["rung2"]["observed_cases"]=counts(stock.read_text())
    report["commands"].append(dict(command="python3 oracle/frames.py check",exit=0))
else:
    report["rung3"]="Apple-only suites and frame harvest skipped. Replayed saved observations."
report["commands"].extend(commands)
report["rust_test_threads"]=int(os.environ["RUST_TEST_THREADS"])
report["rung2"]["descriptor_oracle"]="rustc --edition=2024 -Aunused -O $TMPDIR/plan/plan.rs -o $TMPDIR/plan/observe"
report["rung2"]["descriptor_arms"]=len((folder/"oracle/plan.vectors").read_text().splitlines())
if platform.system()=="Darwin":
    report["rung3"]["early_returns_refused"]=sum(map(len,report["rung3"]["early_return"].values()))
    report["rung3"]["stock_answers_refused"]=report["rung3"]["early_returns_refused"]
    report["rung3"]["binding_cases"]=len(report["rung3"]["early_return"])
    report["rung2"]["sdk"]=counts((work.parent/"sdk.log").read_text())
    report["rung2"]["frames"]=len((folder/"oracle/frames.tsv").read_text().splitlines())
(folder/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
print(report["rung3"],flush=True)
