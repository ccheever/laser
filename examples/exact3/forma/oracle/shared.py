"""Verify the public sibling modules with a separate K caller."""
import hashlib
import json
import sys
from pathlib import Path
import check as c
from vendor import stage
import handoff
import transfers

def probe(src):
    test = json.loads(c.run(c.laser,"test",src,"--json"))
    assert test["ok"] and test["passed"] and test["arms"]==c.arms
    wasm = c.work/(src.stem+".wasm")
    build = json.loads(c.run(c.laser,"build",src,"--release","--lean",
                             "--target=wasm32","-o",wasm,"--json"))
    assert build["ok"] and build["verification_mode"]=="lean4"
    actual = json.loads(c.run("node",c.oracle/"wasm.mjs",wasm))
    assert len(actual)==test["passed"]
    return dict(passed=test["passed"],arms=test["arms"],wasm=actual,
                approved=build["lean_approved"],
                residual=build["lean_total"]-build["lean_approved"])

def verify():
    modules = {}
    dst = c.work / "siblings"
    stage(dst, tests=True)
    for src in sorted(Path("shared").glob("test_*.lsrk")):
        owner = src.with_name(src.name[5:])
        assert owner.is_file()
        modules[str(owner)] = dict(sha256=hashlib.sha256(owner.read_bytes()).hexdigest(),
                                   **probe(dst/src.name))
    assert set(modules)=={str(p) for p in Path("shared").glob("*.lsrk") if not p.name.startswith("test_")}
    audit=json.loads(c.run(sys.executable,"oracle/group_audit.py","shared","recorded"))
    source, counts = handoff.program()
    caller = dst / "test_handoff.lsrk"
    c.write(caller, source)
    consumer = dict(**probe(caller), **counts, sha256=hashlib.sha256(source.encode()).hexdigest())
    packets=handoff.materialized(c)
    consumer["probe_bytes"]=[len(s) for s in packets]
    consumer["probe_sha256"]=[hashlib.sha256(s).hexdigest() for s in packets]
    program=transfers.program()
    example=dst/"test_providers.lsrk"
    c.write(example,program)
    providers=dict(**probe(example),sha256=hashlib.sha256(program.encode()).hexdigest())
    c.stage["shared"] = dict(modules=modules,audit=audit,consumer=consumer,transfers=providers)

if __name__=="__main__":
    c.work=c.target_dir/"forma-shared"
    c.work.mkdir(exist_ok=True,parents=True)
    c.stage=c.report["rung2"]
    verify()
    assert c.report["compiler_pin"]==c.compiler_pin() and c.report["tool_sha256"]==c.tools()
    c.write(Path("shared/evidence.json"),json.dumps(c.report,indent=2)+"\n")
    print(c.stage["shared"])
