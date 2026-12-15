import json
import os
from pathlib import Path
import platform
import hashlib
import sys

HERE = Path.cwd()
sys.path.append(str(HERE.parent/"oracle"))
from join import base_matches, sources, prod, paths, abi_source, peer_abi, names as check_names
from run import LASER, RUST, build, run, verify
from host import native_linker, rust
native_linker()
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"graph"
os.environ["TMPDIR"] = str(OUT)
compiler = os.environ.get("K_PIN") or os.environ.get("LASER_PIN")
e = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         laser=compiler, host=platform.platform(),peer_abi=peer_abi)
for path,versions in base_matches.items():
    print(path, "matches base",versions["matches"],"joining",versions["joined"])
e["base"]=base_matches
src = OUT/"graph.lsrk"
src.write_text(prod)
check_names([src])
for target in ("native64","wasm32"):
    e.setdefault("rung1",{})[target] = verify(src,target)
e["rung1"].update(unit_product="core/product.lsrk via oracle/run.py source()",sources=sources+["graph/"+p for p in paths],
    joined_sha256=hashlib.sha256(prod.encode()).hexdigest(),commands=[
    "laser verify graph.lsrk --target={native64,wasm32} --lean --json",
    "laser build graph_api.lsrk --target=native64 --release --lean --static-lib libgraph.a --emit-abi . --json",
    "laser build graph_api.lsrk --target=wasm32 --release --lean -o graph.wasm --json"])
abi=OUT/"graph_api.lsrk"
abi.write_text(abi_source)
check_names([abi])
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
if not compiler:
    raise RuntimeError("export K_PIN or LASER_PIN for evidence")
from bypass import bypass
skips=bypass(OUT)
e["rustc"]=run("rustc","--version",cwd=RUST,capture=True).strip()
flags = rust()
from reuse import observe
assert observe(flags,OUT)==Path("oracle/reuse.txt").read_text()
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
from mutant import closure
import re
reachable=closure(tests,names)
untested=[name for path in paths for name in re.findall(r"(?m)^(?:pub )?fn (\w+)\(",Path(path).read_text())
          if "fn "+name+"(" not in reachable]
assert not untested,untested
result = json.loads(run(LASER,"test",test,"--json",capture=True))
assert result["ok"] and result["passed"]==len(names) and len(result["arms"])==3
print(result)
e["rung2"] = dict(binding_skips_rejected=skips,commands=["python3 oracle/bypass.py via check.py (standalone binding probe)",
    "CARGO_PROFILE_RELEASE_LTO=false cargo build --release --offline --locked -p exact-layout --message-format=json",
    "rustc --edition=2024 -Copt-level=3 -Cpanic=abort --extern exact_layout=<rlib> oracle/trace.rs -o trace",
    "repeat compilation for oracle/cases.rs and oracle/extra.rs",
    "rustc observation copy of two reuse tree fixtures and compare with oracle/reuse.txt",
    "./trace, ./cases and ./extra compared to committed text vectors",
    "laser test replay.lsrk --json",
    "laser build replay.lsrk --target=wasm32 --release --lean -o test.wasm --wasm-ld-arg -zstack-size=1048576",
    f"node oracle/wasm.mjs test.wasm {len(names)}",
    "laser test mutant_N.lsrk --json for each seed in oracle/mutations.py",
    "cargo test --offline --locked -p exact-layout --test publication --test reuse -- --test-threads=1 in stock and adapted observation mirrors"],
    vectors=len(data.splitlines())+sum(counts.values()),groups=counts,test=result)
build(test,"wasm32",["-o",OUT/"test.wasm","--wasm-ld-arg","-zstack-size=1048576"])
run("node",HERE/"oracle/wasm.mjs",OUT/"test.wasm",str(len(names)))
e["rung2"]["wasm_batches"]=len(names)
from mutations import mutate
e["rung2"]["mutations"]=mutate(LASER,tests,OUT)
e["rung2"]["kmutate_archive"] = dict(
    report="oracle/km.tsv", sha256=hashlib.sha256(Path("oracle/km.tsv").read_bytes()).hexdigest(),
    seed="GRAPH_SEED=17 ./oracle/seed.sh $(cat SOURCES)",
    follow_up="python3 -B oracle/recheck.py lifetime services drain records cache",
    equivalent="mutation-survivors.tsv")
from harvest import harvest
e["rung2"]["fixture_trace"]=harvest()
from adapter.integrate import integrate, overlay
from bypass import adapter_skips
e["rung2"]["mutations_rejected"]=len(e["rung2"]["mutations"])
e["rung3"]={"binding":"rustc --edition=2024 --crate-type=rlib --crate-name=graph_k -Copt-level=3 graph_api.rs -Lnative=. -lstatic=graph -o libgraph_k.rlib","suites":integrate(),"scope":"K graph, core pages, lists and line services. Additional original fixture runs route the two tree cases to K. Separate graph-only trace comparison."}
e["rung3"]["adapter_skips_rejected"]=adapter_skips(overlay(),OUT)
report=json.dumps(e,indent=2)+"\n"
(OUT/"evidence.json").write_text(report)
# The parent removes this file in its disposable group copy before invoking us.
# Never touch a reference report shipped with a checkout.
if not Path("evidence.json").exists():
    Path("evidence.json").write_text(report)
print("Evidence",OUT/"evidence.json")
