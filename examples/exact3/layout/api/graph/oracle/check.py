import json
import os
from pathlib import Path
import platform
import subprocess
import sys

HERE = Path.cwd()
sys.path.insert(0,str(HERE.parent/"oracle"))
from run import LASER, RUST, SOURCES, build, join, run, rust, verify
os.chdir(HERE)
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"graph"
os.environ["TMPDIR"] = str(OUT)
PIN = Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else HERE.parent/"oracle/compiler-pin"
e = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         laser=PIN.read_text().strip(), host=platform.platform())
paths = Path("SOURCES").read_text().split()
prod = "\n".join(p.read_text() for p in [*(HERE.parent/s for s in SOURCES), *map(Path, paths)])
src = OUT/"graph.lsrk"
src.write_text(prod)
for target in ("native64","wasm32"):
    e.setdefault("rung1",{})[target] = verify(src,target)
e["rung1"]["commands"]=["laser verify graph.lsrk --target={native64,wasm32} --lean --json"]
if sys.argv[1:]==["build"]:
    sys.exit(0)
flags = rust()
run("rustc",*flags,HERE/"oracle/trace.rs","-o",OUT/"trace",cwd=RUST)
data = run(OUT/"trace",capture=True)
assert data == Path("oracle/vectors.txt").read_text()
tests = prod+"\n"+Path("oracle/replay.lsrk").read_text()
for i,row in enumerate(data.splitlines()):
    args = ", ".join(f"{n}: {v}" for n,v in zip("seed want_id spent live present empty".split(),row.split(),strict=True))
    tests+=f"\npub fn test_la_graph_{i}() -> bool:\n\tfacets fuel\n\treturn la_graph_trace({args})\n"
test = OUT/"replay.lsrk"
test.write_text(tests)
result = json.loads(run(LASER,"test",test,"--json",capture=True))
assert result["ok"] and result["passed"]==len(data.splitlines()) and len(result["arms"])==3
print(result)
e["rung2"] = dict(commands=["cargo build --offline --locked --release -p exact-layout",
    "rustc --edition=2024 -Copt-level=3 -Cpanic=abort --extern exact_layout=<rlib> oracle/trace.rs -o trace",
    "./trace","laser test replay.lsrk --json"],vectors=len(data.splitlines()),test=result)
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
