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
os.environ.update(TREE_ABI=str(Path.cwd()/"abi/tree.rs"),RUSTFLAGS="-Lnative="+str(Path.cwd()),
                  CARGO_TARGET_DIR=str(Path.cwd()/"integrated-target"),RUST_TEST_THREADS="2")
receipt={}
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
    counts=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",result,re.M)
    if r.returncode or not counts:
        print(result[-4000:])
        sys.exit(f"failed {name} (see {file})")
    passed,failed,ignored=map(sum,zip(*(map(int,c) for c in counts)))
    assert failed==0 and passed>0 and (name!="wide" or ignored==0)
    receipt[name]=dict(command=" ".join(cmd),passed=passed,ignored=ignored)
    print(name,receipt[name],flush=True)
Path("integration.json").write_text(json.dumps(receipt,indent=2))
