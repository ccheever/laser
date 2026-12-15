import json
import os
from pathlib import Path
import platform
import hashlib
import sys

HERE = Path.cwd()
sys.path.append(str(HERE.parent/"oracle"))
from run import LASER, RUST, SOURCES, build, run, rust, verify
from groups import production, names as check_names
sources=list(SOURCES)
for group in ("lengths","text","lists","tree"):
    sources.extend(production(group))
os.chdir(HERE)
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"graph"
os.environ["TMPDIR"] = str(OUT)
PIN = Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else HERE.parent/"oracle/compiler-pin"
e = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         laser=PIN.read_text().strip(), host=platform.platform())
paths = Path("SOURCES").read_text().split()
prod = "\n".join(p.read_text() for p in [*(HERE.parent/s for s in sources), *map(Path, paths)])
src = OUT/"graph.lsrk"
src.write_text(prod)
check_names([src])
for target in ("native64","wasm32"):
    e.setdefault("rung1",{})[target] = verify(src,target)
e["rung1"].update(sources=sources+["graph/"+p for p in paths],
    joined_sha256=hashlib.sha256(prod.encode()).hexdigest(),commands=[
    "laser verify graph.lsrk --target={native64,wasm32} --lean --json",
    "laser build graph_api.lsrk --target=native64 --release --lean --static-lib libgraph.a --emit-abi . --json",
    "laser build graph_api.lsrk --target=wasm32 --release --lean -o graph.wasm --json"])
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
if not os.environ.get("RUST_TREE"):
    raise RuntimeError("set RUST_TREE to the Exact3 checkout")
flags = rust()
run("rustc",*flags,HERE/"oracle/trace.rs","-o",OUT/"trace",cwd=RUST)
data = run(OUT/"trace",capture=True)
assert data == Path("oracle/vectors.txt").read_text()
from replay import tests as generate_tests
run("rustc",*flags,HERE/"oracle/cases.rs","-o",OUT/"cases",cwd=RUST)
cases=run(OUT/"cases",capture=True)
assert cases==Path("oracle/cases.txt").read_text()
run("rustc",*flags,HERE/"oracle/extra.rs","-o",OUT/"extra",cwd=RUST)
assert run(OUT/"extra",capture=True)==Path("oracle/extra.txt").read_text()
generated,names,counts=generate_tests(data,cases)
tests=abi.read_text()+"\n"+generated
test = OUT/"replay.lsrk"
test.write_text(tests)
check_names([test])
result = json.loads(run(LASER,"test",test,"--json",capture=True))
assert result["ok"] and result["passed"]==len(names) and len(result["arms"])==3
print(result)
e["rung2"] = dict(commands=["cargo build --offline --locked --release -p exact-layout",
    "rustc --edition=2024 -Copt-level=3 -Cpanic=abort --extern exact_layout=<rlib> oracle/trace.rs -o trace",
    "repeat compilation for oracle/cases.rs and oracle/extra.rs",
    "./trace, ./cases and ./extra compared to committed text vectors",
    "laser test replay.lsrk --json",
    "laser build replay.lsrk --target=wasm32 --release --lean -o test.wasm --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576",
    f"node oracle/wasm.mjs test.wasm {len(names)}",
    "laser test mutant_N.lsrk --json for each seed in oracle/mutations.py",
    "cargo test --offline --locked -p exact-layout --test publication --test reuse -- --test-threads=1 in stock and adapted observation mirrors"],
    vectors=len(data.splitlines())+sum(counts.values()),groups=counts,test=result)
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
build(test,"wasm32",["-o",OUT/"test.wasm","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576"])
run("node",HERE/"oracle/wasm.mjs",OUT/"test.wasm",str(len(names)))
e["rung2"]["wasm_batches"]=len(names)
from mutations import mutate
e["rung2"]["mutations"]=mutate(LASER,tests,OUT)
from harvest import harvest
e["rung2"]["fixture_trace"]=harvest()
from adapter.integrate import integrate
e["rung2"]["mutations_rejected"]=len(e["rung2"]["mutations"])
e["rung3"]={"binding":"rustc --edition=2024 --crate-type=rlib --crate-name=graph_k -Copt-level=3 graph_api.rs -Lnative=. -lstatic=graph -o libgraph_k.rlib","suites":integrate(),"scope":"Partial graph overlay. Rust still supplies interning, child-list, tree and external cursor payloads."}
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
