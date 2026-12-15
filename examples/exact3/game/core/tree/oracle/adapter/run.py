"""One disposable tree. The original targets and tests are never filtered for integration."""
import json, os, re, subprocess, sys
from pathlib import Path

here=Path(__file__).resolve().parent
game=Path.cwd()/"integrated/game"
subprocess.run([sys.executable,here/"overlay.py"],check=True)
pin=json.loads((game.parent/"package.json").read_text())["packageManager"].split("@")[-1]
bun=Path.home()/(".bun-"+pin)/"bin"
if (bun/"bun").exists():
    os.environ["PATH"]=str(bun)+os.pathsep+os.environ["PATH"]
import bypass
import probe
reference_env=os.environ.copy()
used=bypass.instrument(game)
os.environ.update(TREE_ABI=str(Path.cwd()/"instrumented.rs"),RUSTFLAGS="-Lnative="+str(Path.cwd()),
                  CARGO_TARGET_DIR=str(Path.cwd()/"integrated-target"),RUST_TEST_THREADS="2")
receipt={}
cases=[]
for name,package,extra in [
    ("wide","core",["--test","suite","--","hier::","--include-ignored"]),
    ("camera","camera",[]),
    ("core","core",[]),
]:
    cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-game-"+package]+extra
    print(" ".join(cmd),flush=True)
    file=Path(name+".log")
    with file.open("w") as stream:
        r=subprocess.run(cmd,cwd=game,stdout=stream,stderr=subprocess.STDOUT)
    result=file.read_text()
    if name=="wide": cases+=re.findall(r"^test (hier::\S+) \.\.\. ok$",result,re.M)
    if name=="core": cases+=re.findall(r"^test (hier_tests::\S+) \.\.\. ok$",result,re.M)
    counts=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",result,re.M)
    if r.returncode or not counts:
        print(result[-4000:])
        sys.exit(f"failed {name} (see {file})")
    passed,failed,ignored=map(sum,zip(*(map(int,c) for c in counts)))
    assert failed==0 and passed>0 and (name!="wide" or ignored==0)
    receipt[name]=dict(command=" ".join(cmd),passed=passed,ignored=ignored)
    print(name,receipt[name],flush=True)
assert sorted(cases)==(here.parent/"cases.txt").read_text().splitlines()
receipt["matching_hierarchy_cases"]=len(cases)
receipt["public_reads"]=probe.compare(game,reference_env)
hits={p.name for p in Path("hits").iterdir()}
print("unreached calls",sorted(used-hits),flush=True)
receipt["abi_calls"]=sorted(hits)
receipt["bypass"]=bypass.check(game,cases)
assert hits==used, sorted(used-hits)
Path("integration.json").write_text(json.dumps(receipt,indent=2))
