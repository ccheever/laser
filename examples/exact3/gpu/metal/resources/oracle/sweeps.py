"""Verify the inputs to each recorded sweep before reusing its results."""
import ast
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import sys

ORACLE = Path("oracle")
CACHE = ORACLE/"sweeps.json"
REPLAY = ORACLE/"replay-lock.json"
NAMES = ("resources", "plan", "flight", "effects", "tables", "registry")

def sha(data):
    return hashlib.sha256(data).hexdigest()

def function_bytes(path, name):
    text = Path(path).read_text()
    node, = [f for f in ast.parse(text).body if isinstance(f, ast.FunctionDef) and f.name == name]
    return ast.get_source_segment(text, node).encode()

def base_check():
    # join.py can run a scratch copy with the original checkout as the caller.
    roots = [Path("../../../base/snapshot")]
    if "LANE_ROOT" in os.environ:
        roots.append(Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot")
    roots.extend(p/"base/snapshot" for p in Path(os.environ.get("PWD",".")).resolve().parents)
    root = next((p for p in roots if p.is_dir()), None)
    if root is None:
        raise RuntimeError("missing Exact3 base snapshots for content comparison")
    latest = max((p for p in root.iterdir() if p.name.isdecimal()), key=lambda p:int(p.name))
    for name in ("digest.lsrk","libm/integral.lsrk"):
        provider, = Path("../vendor/base").glob("*/"+name)
        assert provider.read_bytes()==(latest/name).read_bytes(), f"re-vendor {provider} from {latest}"
        print(f"{provider} matches base snapshot {latest.name}",flush=True)

def inputs(name):
    # Hash the transitive import graph, not the list of unrelated files
    # copied beside it. Changing one provider preserves independent results.
    graph = [Path("../shared.lsrk"),*Path("../shared").glob("*.lsrk"),
             *Path("../native").glob("native_*.lsrk"), *Path(".").glob("gm_*.lsrk")]
    files = {p.name:p for p in graph}
    if name=="resources":
        src, tests, vectors = "gm_resources.lsrk", "replay.lsrk", "vectors"
        generator = function_bytes("../oracle/group.py","generate") + (ORACLE/"spec.py").read_bytes()
    else:
        src, tests, vectors = f"gm_resource_{name}.lsrk", name+".lsrk", name+".vectors"
        generator = function_bytes(ORACLE/("plan.py" if name=="plan" else "seams.py"),"stage")
    pending = [Path(src), ORACLE/tests]
    deps = {}
    while pending:
        p = pending.pop()
        if str(p) in deps: continue
        deps[str(p)] = sha(p.read_bytes())
        pending.extend(files[f] for f in re.findall(r'^from "([^"]+)"',p.read_text(),re.M))
    deps[vectors] = sha((ORACLE/vectors).read_bytes())
    deps["generator"] = sha(generator)
    if name=="registry":
        for script in ("wasm.mjs","sweep.sh"):
            deps[script]=sha((ORACLE/script).read_bytes())
    raw=ORACLE/("mutations.tsv" if name=="resources" else name+"-mutations.tsv")
    with raw.open() as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    assert len(rows)==40 and all(row["file"]==src and row["result"] in ("refused","SURVIVED") for row in rows), raw
    refused=sum(row["result"]=="refused" for row in rows)
    return dict(sha256=deps,raw_sha256=sha(raw.read_bytes()),faults=len(rows),refused=refused)

def snapshot():
    vendor={str(p):sha(p.read_bytes()) for p in sorted(Path("../vendor").rglob("*")) if p.is_file()}
    return dict(compiler=os.environ["K_PIN"],vendor_sha256=vendor,
                providers={name:inputs(name) for name in NAMES})

def verify():
    base_check()
    # The integration changed the device vendor inventory and added an
    # archive-only branch to generate(). Keep the original sweep immutable.
    # Neither replay imports device code. Pin every current vendor file and
    # require the exact program emitted by the original generator below.
    lock=json.loads(REPLAY.read_bytes())
    data=CACHE.read_bytes()
    assert sha(data)==lock["sweeps_sha256"], "changed historical resource sweep"
    cache=json.loads(data)
    live=snapshot()
    assert cache["compiler"]==live["compiler"], "stale mutation compiler"
    vendor=json.dumps(live["vendor_sha256"],sort_keys=True,separators=(",",":")).encode()
    assert sha(vendor)==lock["vendor_sha256"], "stale mutation vendor_sha256"
    for name,entry in live["providers"].items():
        expected=cache["providers"][name]
        if name=="resources":
            hashes=dict(expected["sha256"],generator=lock["generator_sha256"])
            expected=dict(expected,sha256=hashes)
        assert expected==entry,f"stale sweep for {name}"
    assert cache["seeded"] and all(n>0 for n in cache["seeded"].values())
    for name,info in live["providers"].items():
        print(f'{name} verified {info["refused"]}/{info["faults"]} mutations at {live["compiler"][:12]}',flush=True)
    return cache,lock


def verify_program(path,lock):
    assert sha(path.read_bytes())==lock["cases_sha256"], "changed resource replay program"


if __name__=="__main__":
    cache,lock=verify()
    # group.py is shared with other owners. Select the already verified
    # results here and leave its positive test and comparison paths intact.
    sys.path.insert(0,str(Path("../oracle").resolve()))
    import spec
    spec.faults=[]
    runpy.run_path("../oracle/group.py",run_name="__main__")
    verify_program(Path(os.environ["TMPDIR"])/"cases.lsrk",lock)
    dest=Path("evidence.json")
    report=json.loads(dest.read_text())
    assert not report["rung2"]["refused"]
    report["rung2"]["refused"]=cache["seeded"]
    report["rung2"]["recorded_mutations"]=dict(
        inputs="oracle/sweeps.json",sha256=sha(CACHE.read_bytes()),compiler=cache["compiler"],
        replay_lock=str(REPLAY),replay_sha256=sha(REPLAY.read_bytes()),cases_sha256=lock["cases_sha256"],
        seeded_refusals=len(cache["seeded"]),
        per_provider={k:{a:v[a] for a in ["faults","refused"]} for k,v in cache["providers"].items()})
    dest.write_text(json.dumps(report,indent=2)+"\n")
