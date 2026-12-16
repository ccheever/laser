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
rust = Path(os.environ["RUST_TREE"]).resolve()/"gpu"
tree = work/"gpu"
commands = []
def run(args, log, expected_failure=False):
    p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/log).write_text(p.stdout)
    name = " ".join(map(str,args)).replace(str(work),"$GM_WORK").replace(os.environ["LASER"],"$LASER").replace(str(rust),"$RUST_TREE/gpu")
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
    return results

report= json.loads((folder/"evidence.json").read_text())
report["joined"]=joined(work,run,False)
if platform.system()=="Darwin":
    report["rung3"]=apple()
    stock=Path(os.environ["TMPDIR"])/"frames.log"
    report["rung2"]["observed_cases"]=counts(stock.read_text())
    report["commands"].append(dict(command="python3 oracle/frames.py check",exit=0))
else:
    report["rung3"]="Apple-only suites and frame harvest skipped. Replayed saved observations."
report["commands"].extend(commands)
(folder/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
print(report["rung3"],flush=True)
