import json
import os
from pathlib import Path
import platform
import subprocess
import sys

HERE = Path.cwd()
sys.path.append(str(HERE.parent/"oracle"))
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
abi=OUT/"graph_api.lsrk"
abi.write_text(prod+"\n"+Path("oracle/adapter/abi.lsrk").read_text())
build(abi,"native64",["--static-lib",OUT/"libgraph.a","--emit-abi",OUT])
build(abi,"wasm32",["-o",OUT/"graph.wasm"])
if sys.argv[1:]==["build"]:
    sys.exit(0)
if sys.argv[1:]==["bench"]:
    from bench import benchmark
    benchmark()
    sys.exit(0)
flags = rust()
run("rustc",*flags,HERE/"oracle/trace.rs","-o",OUT/"trace",cwd=RUST)
data = run(OUT/"trace",capture=True)
assert data == Path("oracle/vectors.txt").read_text()
from replay import tests as generate_tests
run("rustc",*flags,HERE/"oracle/cases.rs","-o",OUT/"cases",cwd=RUST)
cases=run(OUT/"cases",capture=True)
assert cases==Path("oracle/cases.txt").read_text()
generated,names,counts=generate_tests(data,cases)
tests=abi.read_text()+"\n"+generated
test = OUT/"replay.lsrk"
test.write_text(tests)
result = json.loads(run(LASER,"test",test,"--json",capture=True))
assert result["ok"] and result["passed"]==len(names) and len(result["arms"])==3
print(result)
e["rung2"] = dict(commands=["cargo build --offline --locked --release -p exact-layout",
    "rustc --edition=2024 -Copt-level=3 -Cpanic=abort --extern exact_layout=<rlib> oracle/trace.rs -o trace",
    "./trace","laser test replay.lsrk --json"],vectors=len(data.splitlines())+sum(counts.values()),groups=counts,test=result)
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
from adapter.integrate import integrate
e["rung3"]={"suites":integrate(),"scope":"Partial graph overlay. Peer services and column records remain in Rust."}
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
